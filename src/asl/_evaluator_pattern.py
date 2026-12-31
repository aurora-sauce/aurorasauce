# 🔎 正規表現の組み込み
# Evaluator のミックスインとして使う。単体では使わない。
# メソッド本文は分割前の evaluator.py からそのまま移した。


import re

from ._evaluator_common import (
    _PATTERN_LIMIT,
    _PATTERN_REPEAT_LIMIT,
    _PATTERN_RESULT_LIMIT,
    _PATTERN_TEXT_LIMIT,
    _TEXT_RESULT_LIMIT,
    AslRuntimeError,
    _is_number,
)


class _PatternMixin:
    """🔎 正規表現の組み込み。Evaluator のミックスインとして使う。"""

    # 📌 正規表現（Phase 27 / 42 / 53 / 64 / 75 / 86 / 97 / 108 / 119 / 130）
    def _pattern_builtin(
        self, name: str, values: list[object], line: int
    ) -> object:
        # 🔎 pattern_matches(文字列, パターン) のように、対象の
        # 文字列を先に書く（contains / replace / split と同じ順）。
        # 最後の引数は省略できる指定で、"i" は大小を区別しない、
        # "m" は ^ $ が行頭・行末にも一致、"s" は . が改行にも
        # 一致する。パターンの書き方は一般的な正規表現にそろえ、
        # 文字列リテラルにそのまま書ける（\d は数字、\. は点）。
        if name == "pattern_escape":
            # 🔎 文字そのものとして探せる形に変える（. や * の
            # ような記号の前に \ を付ける）。空の文字列はそのまま。
            if not isinstance(values[0], str):
                raise AslRuntimeError(
                    f"line {line}: {name} に渡せるのは文字列だけです"
                )
            if len(values[0]) > _PATTERN_TEXT_LIMIT:
                raise AslRuntimeError(
                    f"line {line}: {name} の文字列は "
                    f"{_PATTERN_TEXT_LIMIT} 文字までです"
                )
            return re.escape(values[0])
        if name == "is_valid_pattern":
            # 🔎 パターンとして使えるかを true / false で返す。
            # 空・長すぎる・形の誤り・重すぎる形・知らない指定は
            # false（文字列でない引数だけはエラーにする）。
            if not isinstance(values[0], str):
                raise AslRuntimeError(
                    f"line {line}: {name} のパターンは"
                    "文字列で書いてください"
                )
            if len(values) > 1 and not isinstance(values[1], str):
                raise AslRuntimeError(
                    f"line {line}: {name} の指定は"
                    "文字列で書いてください"
                )
            try:
                self._compile_pattern(name, values[0], values[1:], line)
            except AslRuntimeError:
                return False
            return True
        if name in ("pattern_group_count", "pattern_group_names"):
            # 🔎 パターン自体のグループの個数（全体は数えない）と、
            # 名前付きグループの名前を番号の順に返す。
            pattern = self._compile_pattern(
                name, values[0], values[1:], line
            )
            if name == "pattern_group_count":
                return pattern.groups
            return [
                group_name
                for group_name, _ in sorted(
                    pattern.groupindex.items(), key=lambda item: item[1]
                )
            ]
        if name == "pattern_has_group":
            # 🔎 パターンにそのグループがあるかを返す。番号
            # （0 は一致全体）か名前で書き、無いグループは
            # エラーでなく false にする。形の違いはエラー。
            group_value = values[1]
            self._check_pattern_group_shape(name, group_value, line)
            pattern = self._compile_pattern(
                name, values[0], values[2:], line
            )
            if isinstance(group_value, str):
                return group_value in pattern.groupindex
            return int(group_value) <= pattern.groups
        if name == "pattern_matches_empty":
            # 🔎 空の文字列に一致するかを返す。形の誤りや重すぎる
            # パターンは、検証ではなく通常のエラーにする。
            pattern = self._compile_pattern(
                name, values[0], values[1:], line
            )
            return pattern.search("") is not None
        text = values[0]
        if not isinstance(text, str):
            raise AslRuntimeError(
                f"line {line}: {name} に渡せるのは文字列だけです"
            )
        if len(text) > _PATTERN_TEXT_LIMIT:
            raise AslRuntimeError(
                f"line {line}: {name} の文字列は "
                f"{_PATTERN_TEXT_LIMIT} 文字までです"
            )
        replacement: str | None = None
        limit: int | None = None
        end_limit: int | None = None
        position = 0
        group_value: object = None
        mask = "*"
        if name in (
            "pattern_replace",
            "pattern_replace_first",
            "pattern_replace_last",
            "pattern_replace_times",
            "pattern_replace_nth",
        ):
            if not isinstance(values[2], str):
                raise AslRuntimeError(
                    f"line {line}: {name} の置き換える文字列は"
                    "文字列で書いてください"
                )
            replacement = values[2]
            if name == "pattern_replace_times":
                # 🔎 置き換える回数は 0 以上の整数（0 はそのまま）。
                limit = self._pattern_limit(
                    name, values[3], "置き換える回数", 0, line
                )
                flag_values = values[4:]
            elif name == "pattern_replace_nth":
                # 🔎 置き換えるのは n 番目（1 始まり）の一致だけ。
                limit = self._pattern_limit(
                    name, values[3], "何番目か", 1, line
                )
                flag_values = values[4:]
            else:
                flag_values = values[3:]
        elif name in (
            "pattern_take_matches",
            "pattern_drop_matches",
            "pattern_has_at_least",
            "pattern_has_at_most",
            "pattern_has_exactly",
            "pattern_matches_min_length",
            "pattern_matches_max_length",
            "pattern_matches_of_length",
        ):
            # 🔎 件数と長さは 0 以上の整数。件数は一致の件数
            # より多くてもよく、長さは両端を含む。
            label = (
                "長さ"
                if name
                in (
                    "pattern_matches_min_length",
                    "pattern_matches_max_length",
                    "pattern_matches_of_length",
                )
                else "件数"
            )
            limit = self._pattern_limit(name, values[2], label, 0, line)
            flag_values = values[3:]
        elif name in (
            "pattern_matches_between",
            "pattern_remove_between",
            "pattern_replace_between",
        ):
            # 🔎 範囲は n 番目から m 番目まで（どちらも 1 始まりで
            # 両端を含む）。置換だけ置き換える文字列が間に入る。
            offset = 0
            if name == "pattern_replace_between":
                if not isinstance(values[2], str):
                    raise AslRuntimeError(
                        f"line {line}: {name} の置き換える文字列は"
                        "文字列で書いてください"
                    )
                replacement = values[2]
                offset = 1
            limit = self._pattern_limit(
                name, values[2 + offset], "開始の何番目か", 1, line
            )
            end_limit = self._pattern_limit(
                name, values[3 + offset], "終了の何番目か", 1, line
            )
            if end_limit < limit:
                raise AslRuntimeError(
                    f"line {line}: {name} の終了の何番目かは"
                    "開始の何番目か以上で書いてください"
                )
            flag_values = values[4 + offset :]
        elif name == "pattern_replace_group":
            # 🔎 グループは番号（0 は一致全体）か名前で書き、
            # 置き換える文字列の $1 などは一致全体を基準にする。
            group_value = values[2]
            self._check_pattern_group_shape(name, group_value, line)
            if not isinstance(values[3], str):
                raise AslRuntimeError(
                    f"line {line}: {name} の置き換える文字列は"
                    "文字列で書いてください"
                )
            replacement = values[3]
            flag_values = values[4:]
        elif name == "pattern_split_limit":
            # 🔎 分ける件数の上限は 1 以上の整数（1 はそのまま）。
            limit = self._pattern_limit(
                name, values[2], "分ける件数", 1, line
            )
            flag_values = values[3:]
        elif name in ("pattern_matches_at", "pattern_find_nth"):
            if name == "pattern_matches_at":
                # 🔎 一致を確かめる位置は 0 始まりで、文字列の
                # 長さと同じ位置（末尾）まで書ける。
                position = self._pattern_limit(
                    name, values[2], "位置", 0, line
                )
                if position > len(text):
                    raise AslRuntimeError(
                        f"line {line}: {name} の位置は "
                        f"0 から {len(text)} までの整数で"
                        "書いてください"
                    )
            else:
                # 🔎 取り出すのは n 番目（1 始まり）の一致。
                limit = self._pattern_limit(
                    name, values[2], "何番目か", 1, line
                )
            flag_values = values[3:]
        elif name in (
            "pattern_wrap_matches",
            "pattern_wrap_first_match",
            "pattern_wrap_last_match",
        ):
            # 🔎 一致の前後に付ける文字列は、どちらも文字列で
            # 書く（空の文字列でもよい）。
            for label, value in (
                ("前に付ける文字列", values[2]),
                ("後ろに付ける文字列", values[3]),
            ):
                if not isinstance(value, str):
                    raise AslRuntimeError(
                        f"line {line}: {name} の{label}は"
                        "文字列で書いてください"
                    )
            flag_values = values[4:]
        elif name in (
            "pattern_find_from",
            "pattern_find_all_from",
            "pattern_count_from",
        ):
            # 🔎 探し始める位置は 0 始まりで、文字列の長さと同じ
            # 位置（末尾）まで書ける。
            position = self._pattern_limit(
                name, values[2], "開始位置", 0, line
            )
            if position > len(text):
                raise AslRuntimeError(
                    f"line {line}: {name} の開始位置は "
                    f"0 から {len(text)} までの整数で"
                    "書いてください"
                )
            flag_values = values[3:]
        elif name in (
            "pattern_group",
            "pattern_group_all",
            "pattern_group_span",
            "pattern_group_spans_all",
            "pattern_named_group_all",
        ):
            group_value = values[2]
            self._check_pattern_group_shape(name, group_value, line)
            if name == "pattern_named_group_all" and not isinstance(
                group_value, str
            ):
                raise AslRuntimeError(
                    f"line {line}: {name} のグループは"
                    "名前で書いてください"
                )
            flag_values = values[3:]
        elif name == "pattern_join_matches":
            # 🔎 一致同士をつなぐ区切りは文字列で書く
            # （空の文字列でもよい）。
            if not isinstance(values[2], str):
                raise AslRuntimeError(
                    f"line {line}: {name} の区切りは"
                    "文字列で書いてください"
                )
            flag_values = values[3:]
        elif name in (
            "pattern_matches_containing",
            "pattern_matches_starting_with",
            "pattern_matches_ending_with",
            "pattern_matches_not_containing",
            "pattern_matches_not_starting_with",
            "pattern_matches_not_ending_with",
        ):
            # 🔎 一致の中身で絞る部分・接頭辞・接尾辞は文字列で
            # 書く（空の文字列はどの一致にも合う）。
            label = {
                "pattern_matches_containing": "部分",
                "pattern_matches_starting_with": "接頭辞",
                "pattern_matches_ending_with": "接尾辞",
                "pattern_matches_not_containing": "部分",
                "pattern_matches_not_starting_with": "接頭辞",
                "pattern_matches_not_ending_with": "接尾辞",
            }[name]
            if not isinstance(values[2], str):
                raise AslRuntimeError(
                    f"line {line}: {name} の{label}は"
                    "文字列で書いてください"
                )
            flag_values = values[3:]
        elif name == "pattern_remove_nth":
            # 🔎 取り除くのは n 番目（1 始まり）の一致だけ。
            limit = self._pattern_limit(
                name, values[2], "何番目か", 1, line
            )
            flag_values = values[3:]
        elif name in (
            "pattern_every_nth_match",
            "pattern_nth_from_end_match",
        ):
            # 🔎 n 個おきの間隔と後ろからの何番目かは 1 以上の
            # 整数（1 個おきは全件、後ろから 1 番目は最後）。
            label = (
                "間隔"
                if name == "pattern_every_nth_match"
                else "何番目か"
            )
            limit = self._pattern_limit(name, values[2], label, 1, line)
            flag_values = values[3:]
        elif name == "pattern_matches_length_between":
            # 🔎 長さの範囲は 0 以上の整数で、両端を含む。大きい
            # 側は小さい側以上で書く。
            limit = self._pattern_limit(
                name, values[2], "短い側の長さ", 0, line
            )
            end_limit = self._pattern_limit(
                name, values[3], "長い側の長さ", 0, line
            )
            if end_limit < limit:
                raise AslRuntimeError(
                    f"line {line}: {name} の長い側の長さは"
                    "短い側の長さ以上で書いてください"
                )
            flag_values = values[4:]
        elif name in (
            "pattern_matches_longer_than",
            "pattern_matches_shorter_than",
        ):
            # 🔎 比べる長さは 0 以上の整数。同じ長さの一致は
            # どちらにも含めない。
            limit = self._pattern_limit(name, values[2], "長さ", 0, line)
            flag_values = values[3:]
        elif name in (
            "pattern_drop_shortest_matches",
            "pattern_drop_longest_matches",
            "pattern_keep_shortest_matches",
            "pattern_keep_longest_matches",
            "pattern_count_matches_longer_than",
            "pattern_count_matches_shorter_than",
        ):
            # 🔎 取り除く・保持する個数と、比べる境界は
            # 0 以上の整数。個数の上限は一致の件数が
            # 分かってから確かめる。
            label = (
                "境界"
                if name
                in (
                    "pattern_count_matches_longer_than",
                    "pattern_count_matches_shorter_than",
                )
                else "個数"
            )
            limit = self._pattern_limit(name, values[2], label, 0, line)
            flag_values = values[3:]
        elif name == "pattern_reverse_sort_range_matches":
            # 🔎 範囲は 0 始まりで、終了位置の一致は範囲に
            # 含めない（空の範囲は写し）。上限は一致の
            # 件数が分かってから確かめる。
            limit = self._pattern_limit(
                name, values[2], "開始位置", 0, line
            )
            end_limit = self._pattern_limit(
                name, values[3], "終了位置", 0, line
            )
            if end_limit < limit:
                raise AslRuntimeError(
                    f"line {line}: {name} の開始位置は"
                    "終了位置以下で書いてください"
                )
            flag_values = values[4:]
        elif name == "pattern_wrap_nth_match":
            # 🔎 囲むのは n 番目（1 始まり）の一致だけ。前後に
            # 付ける文字列はどちらも文字列で書く（空でもよい）。
            limit = self._pattern_limit(
                name, values[2], "何番目か", 1, line
            )
            for label, value in (
                ("前に付ける文字列", values[3]),
                ("後ろに付ける文字列", values[4]),
            ):
                if not isinstance(value, str):
                    raise AslRuntimeError(
                        f"line {line}: {name} の{label}は"
                        "文字列で書いてください"
                    )
            flag_values = values[5:]
        elif name == "pattern_mask_between":
            # 🔎 伏せるのは n 番目から m 番目まで（どちらも
            # 1 始まりで両端を含む）の一致。伏せる文字は
            # 1 文字で、省略時は *（指定を書く場合は伏せる
            # 文字も書く）。
            limit = self._pattern_limit(
                name, values[2], "開始の何番目か", 1, line
            )
            end_limit = self._pattern_limit(
                name, values[3], "終了の何番目か", 1, line
            )
            if end_limit < limit:
                raise AslRuntimeError(
                    f"line {line}: {name} の終了の何番目かは"
                    "開始の何番目か以上で書いてください"
                )
            if len(values) > 4:
                if not isinstance(values[4], str) or len(values[4]) != 1:
                    raise AslRuntimeError(
                        f"line {line}: {name} の伏せる文字は "
                        "1 文字で書いてください"
                    )
                mask = values[4]
            flag_values = values[5:]
        elif name == "pattern_mask_nth":
            # 🔎 伏せるのは n 番目（1 始まり）の一致だけ。伏せる
            # 文字は 1 文字で、省略時は *（指定を書く場合は
            # 伏せる文字も書く）。
            limit = self._pattern_limit(
                name, values[2], "何番目か", 1, line
            )
            if len(values) > 3:
                if not isinstance(values[3], str) or len(values[3]) != 1:
                    raise AslRuntimeError(
                        f"line {line}: {name} の伏せる文字は "
                        "1 文字で書いてください"
                    )
                mask = values[3]
            flag_values = values[4:]
        elif name in ("pattern_mask", "pattern_mask_first", "pattern_mask_last"):
            # 🔎 伏せる文字は 1 文字だけ。省略時は * で、指定を
            # 書く場合は伏せる文字も書く。
            if len(values) > 2:
                if not isinstance(values[2], str) or len(values[2]) != 1:
                    raise AslRuntimeError(
                        f"line {line}: {name} の伏せる文字は "
                        "1 文字で書いてください"
                    )
                mask = values[2]
            flag_values = values[3:]
        else:
            flag_values = values[2:]
        pattern = self._compile_pattern(
            name,
            values[1],
            flag_values,
            line,
            end_anchor=name == "pattern_ends_with",
        )
        if name == "pattern_matches":
            # 🔎 文字列のどこかに一致すれば true（全体でなくてよい）。
            return pattern.search(text) is not None
        if name == "pattern_full_matches":
            # 🔎 文字列全体が一致したときだけ true。
            return pattern.fullmatch(text) is not None
        if name == "pattern_starts_with":
            # 🔎 文字列の先頭から一致すれば true（全体でなくてよい）。
            return pattern.match(text) is not None
        if name == "pattern_ends_with":
            # 🔎 文字列の末尾で終わる一致があれば true。組み立てる
            # ときに末尾へ固定しているため、重なった一致も見落とさない。
            return pattern.search(text) is not None
        if name == "pattern_find":
            # 🔎 最初に一致した部分を返す。一致しなければ空の文字列
            # （空の部分に一致した場合も空の文字列になる。区別したい
            # ときは pattern_matches / pattern_groups で確かめる）。
            found = pattern.search(text)
            return "" if found is None else found.group()
        if name == "pattern_find_from":
            # 🔎 指定した位置から探し、最初に一致した部分を返す。
            # 位置より前に始まる一致は対象にしない。
            found = pattern.search(text, position)
            return "" if found is None else found.group()
        if name == "pattern_find_all":
            # 🔎 一致した部分をすべて、現れた順にリストで返す。
            result = [found.group() for found in pattern.finditer(text)]
            if len(result) > _PATTERN_RESULT_LIMIT:
                raise AslRuntimeError(
                    f"line {line}: {name} の結果は "
                    f"{_PATTERN_RESULT_LIMIT} 件までです"
                )
            return result
        if name == "pattern_groups":
            # 🔎 最初の一致を、全体・1 番目のグループ・2 番目…の順に
            # リストで返す。一致しなければ空のリスト。一致しなかった
            # グループ（(卵)? のような任意の部分）は空の文字列にする。
            found = pattern.search(text)
            if found is None:
                return []
            return [found.group()] + [
                "" if group is None else group
                for group in found.groups()
            ]
        if name in (
            "pattern_count",
            "pattern_find_last",
            "pattern_position",
            "pattern_last_position",
            "pattern_groups_all",
            "pattern_positions",
            "pattern_spans",
            "pattern_named_groups_all",
        ):
            # 🔎 一致をすべて集めてから答える。件数の上限は
            # pattern_find_all と同じで、超えたらエラーにする。
            matches = list(pattern.finditer(text))
            if len(matches) > _PATTERN_RESULT_LIMIT:
                raise AslRuntimeError(
                    f"line {line}: {name} の結果は "
                    f"{_PATTERN_RESULT_LIMIT} 件までです"
                )
            if name == "pattern_count":
                return len(matches)
            if name == "pattern_find_last":
                # 🔎 最後に一致した部分。無ければ空の文字列。
                return matches[-1].group() if matches else ""
            if name == "pattern_position":
                # 🔎 最初の一致の始まる位置（0 始まり）。無ければ
                # -1（index_of と同じ流儀）。
                return matches[0].start() if matches else -1
            if name == "pattern_last_position":
                return matches[-1].start() if matches else -1
            if name == "pattern_positions":
                # 🔎 すべての一致の始まる位置を、現れた順に返す。
                return [found.start() for found in matches]
            if name == "pattern_spans":
                # 🔎 すべての一致を、開始位置と終了位置（その位置の
                # 文字は含まない）の組で返す。
                return [[found.start(), found.end()] for found in matches]
            if name == "pattern_named_groups_all":
                # 🔎 すべての一致の名前付きグループを辞書のリストで
                # 返す。一致しなかったグループは空の文字列にする。
                return [
                    {
                        key: "" if value is None else value
                        for key, value in found.groupdict().items()
                    }
                    for found in matches
                ]
            # 🔎 すべての一致を、pattern_groups と同じ形のリストの
            # リストで返す。一致しなければ空のリスト。
            return [
                [found.group()]
                + ["" if group is None else group for group in found.groups()]
                for found in matches
            ]
        if name == "pattern_matches_at":
            # 🔎 指定した位置から始まる一致があるかを返す。
            return pattern.match(text, position) is not None
        if name in (
            "pattern_any_line_matches",
            "pattern_all_lines_match",
        ):
            # 🔎 行の分け方は split_lines と同じ。行が無い文字列
            # （空の文字列）は、どちらも false にする。
            lines = self._split_lines(text)
            if not lines:
                return False
            if name == "pattern_any_line_matches":
                return any(
                    pattern.search(line_text) is not None
                    for line_text in lines
                )
            return all(
                pattern.search(line_text) is not None
                for line_text in lines
            )
        if name in ("pattern_before", "pattern_after"):
            # 🔎 最初の一致より前・後ろを取り出す。一致が無ければ
            # 前は文字列全体、後ろは空の文字列（partition と同じ）。
            found = pattern.search(text)
            if found is None:
                return text if name == "pattern_before" else ""
            if name == "pattern_before":
                return text[: found.start()]
            return text[found.end() :]
        if name == "pattern_group_all":
            # 🔎 すべての一致から、指定したグループだけを順に
            # 取り出す。一致しなかった任意のグループは空の文字列。
            group_number = self._pattern_group_number(
                pattern, group_value, name, line
            )
            result = [
                found.group(group_number) or ""
                for found in pattern.finditer(text)
            ]
            if len(result) > _PATTERN_RESULT_LIMIT:
                raise AslRuntimeError(
                    f"line {line}: {name} の結果は "
                    f"{_PATTERN_RESULT_LIMIT} 件までです"
                )
            return result
        if name == "pattern_find_nth":
            # 🔎 n 番目（1 始まり）の一致。無ければ空の文字列。
            assert limit is not None
            for index, found in enumerate(pattern.finditer(text), 1):
                if index == limit:
                    return found.group()
            return ""
        if name in (
            "pattern_longest_match",
            "pattern_shortest_match",
            "pattern_unique_matches",
            "pattern_match_lengths",
            "pattern_total_match_length",
            "pattern_match_ratio",
            "pattern_join_matches",
        ):
            # 🔎 一致をすべて集めてから答える。最長・最短の
            # 同点は先に現れた一致で、一致が無ければ空の文字列。
            # 重複を除いた一覧は現れた順を保つ。割合は一致した
            # 文字数の合計を文字列の長さで割り、空の文字列は 0。
            matches = [found.group() for found in pattern.finditer(text)]
            if name == "pattern_longest_match":
                return max(matches, key=len) if matches else ""
            if name == "pattern_shortest_match":
                return min(matches, key=len) if matches else ""
            if name == "pattern_total_match_length":
                return sum(len(match) for match in matches)
            if name == "pattern_match_ratio":
                if not text:
                    return 0.0
                return sum(len(match) for match in matches) / len(text)
            if name == "pattern_join_matches":
                separator = values[2]
                assert isinstance(separator, str)
                total = sum(len(match) for match in matches) + len(
                    separator
                ) * max(0, len(matches) - 1)
                if total > _TEXT_RESULT_LIMIT:
                    raise AslRuntimeError(
                        f"line {line}: {name} の結果は "
                        f"{_TEXT_RESULT_LIMIT} 文字までです"
                    )
                return separator.join(matches)
            if name == "pattern_unique_matches":
                result = list(dict.fromkeys(matches))
            else:
                result = [len(match) for match in matches]
            if len(result) > _PATTERN_RESULT_LIMIT:
                raise AslRuntimeError(
                    f"line {line}: {name} の結果は "
                    f"{_PATTERN_RESULT_LIMIT} 件までです"
                )
            return result
        if name == "pattern_lines_without_matching":
            # 🔎 改行で分けた行のうち、どこにも一致しない行だけを
            # 返す。分け方は split_lines と同じ。
            result = [
                line_text
                for line_text in self._split_lines(text)
                if pattern.search(line_text) is None
            ]
            if len(result) > _PATTERN_RESULT_LIMIT:
                raise AslRuntimeError(
                    f"line {line}: {name} の結果は "
                    f"{_PATTERN_RESULT_LIMIT} 件までです"
                )
            return result
        if name in ("pattern_find_all_from", "pattern_count_from"):
            # 🔎 指定した位置から探した一致の全件と件数。位置より
            # 前に始まる一致は対象にしない。
            result = [
                found.group()
                for found in pattern.finditer(text, position)
            ]
            if name == "pattern_count_from":
                return len(result)
            if len(result) > _PATTERN_RESULT_LIMIT:
                raise AslRuntimeError(
                    f"line {line}: {name} の結果は "
                    f"{_PATTERN_RESULT_LIMIT} 件までです"
                )
            return result
        if name == "pattern_group_span":
            # 🔎 最初の一致から、番号（0 は全体）か名前で指定した
            # グループの開始・終了位置の組を返す。一致しない場合と、
            # 任意のグループが一致しなかった場合は空のリスト。
            group_number = self._pattern_group_number(
                pattern, group_value, name, line
            )
            found = pattern.search(text)
            if found is None:
                return []
            start, end = found.span(group_number)
            if start == -1:
                return []
            return [start, end]
        if name == "pattern_remove_nth":
            # 🔎 n 番目（1 始まり）の一致だけを取り除く。
            # 無ければそのまま返す。
            return self._pattern_replace(
                pattern, text, "", name, line, nth=limit
            )
        if name in (
            "pattern_take_matches",
            "pattern_drop_matches",
            "pattern_matches_between",
            "pattern_match_frequencies",
            "pattern_most_common_match",
            "pattern_least_common_match",
        ):
            # 🔎 一致をすべて集めてから答える。件数を限る抽出は
            # 一致より多く指定してもある分だけ、範囲の抽出は
            # 両端を含み、範囲が一致の件数を超えた分は無いものと
            # する。出現回数は最初に現れた順で、同点の最頻・
            # 最少は先に現れた一致、一致が無ければ空の文字列。
            matches = [found.group() for found in pattern.finditer(text)]
            if len(matches) > _PATTERN_RESULT_LIMIT:
                raise AslRuntimeError(
                    f"line {line}: {name} の結果は "
                    f"{_PATTERN_RESULT_LIMIT} 件までです"
                )
            if name == "pattern_take_matches":
                assert limit is not None
                return matches[:limit]
            if name == "pattern_drop_matches":
                assert limit is not None
                return matches[limit:]
            if name == "pattern_matches_between":
                assert limit is not None and end_limit is not None
                return matches[limit - 1 : end_limit]
            frequencies: dict[str, int] = {}
            for match in matches:
                frequencies[match] = frequencies.get(match, 0) + 1
            if name == "pattern_match_frequencies":
                return frequencies
            if not frequencies:
                return ""
            if name == "pattern_most_common_match":
                return max(frequencies, key=lambda key: frequencies[key])
            return min(frequencies, key=lambda key: frequencies[key])
        if name in (
            "pattern_count_lines_matching",
            "pattern_count_lines_without_matching",
            "pattern_first_line_matching",
            "pattern_last_line_matching",
        ):
            # 🔎 行の分け方は split_lines と同じ。件数は一致する
            # 行としない行を数え、最初・最後は一致する行だけを
            # 対象にし、無ければ空の文字列にする。
            lines = self._split_lines(text)
            matching = [
                line_text
                for line_text in lines
                if pattern.search(line_text) is not None
            ]
            if name == "pattern_count_lines_matching":
                return len(matching)
            if name == "pattern_count_lines_without_matching":
                return len(lines) - len(matching)
            if name == "pattern_first_line_matching":
                return matching[0] if matching else ""
            return matching[-1] if matching else ""
        if name == "pattern_group_spans_all":
            # 🔎 すべての一致から、番号（0 は全体）か名前で指定
            # したグループの開始・終了位置の組を順に返す。任意の
            # グループが一致しなかった一致は空のリストにする。
            group_number = self._pattern_group_number(
                pattern, group_value, name, line
            )
            result = []
            for found in pattern.finditer(text):
                start, end = found.span(group_number)
                result.append([] if start == -1 else [start, end])
                if len(result) > _PATTERN_RESULT_LIMIT:
                    raise AslRuntimeError(
                        f"line {line}: {name} の結果は "
                        f"{_PATTERN_RESULT_LIMIT} 件までです"
                    )
            return result
        if name in (
            "pattern_remove_between",
            "pattern_replace_between",
        ):
            # 🔎 n 番目から m 番目まで（両端を含む）の一致だけを
            # 取り除く・置き換える。範囲に一致が無ければそのまま。
            return self._pattern_replace(
                pattern,
                text,
                "" if name == "pattern_remove_between" else replacement,
                name,
                line,
                range_start=limit,
                range_end=end_limit,
            )
        if name in (
            "pattern_has_at_least",
            "pattern_has_at_most",
            "pattern_has_exactly",
            "pattern_sort_matches",
            "pattern_reverse_matches",
            "pattern_matches_min_length",
            "pattern_matches_max_length",
            "pattern_gaps",
            "pattern_gap_lengths",
            "pattern_before_last",
            "pattern_after_last",
            "pattern_named_group_all",
            "pattern_remove_lines_matching",
        ):
            # 🔎 件数の判定は一致の件数と比べ、並び替えは文字
            # コード順、逆順は現れた順の逆にする。長さでの抽出は
            # 両端を含み、一致の間の部分は最初と最後の外側を
            # 含めない。最後の一致の前後は、一致が無ければ前が
            # 文字列全体・後ろが空の文字列になる。名前付き
            # グループの全件は、一致しなかった任意のグループを
            # 空の文字列にし、無い名前はエラーにする。行の
            # 取り除きは split_lines と同じ分け方でつなぎ直す。
            if name == "pattern_remove_lines_matching":
                result_lines = [
                    line_text
                    for line_text in self._split_lines(text)
                    if pattern.search(line_text) is None
                ]
                return "\n".join(result_lines)
            found_matches = list(pattern.finditer(text))
            if len(found_matches) > _PATTERN_RESULT_LIMIT:
                raise AslRuntimeError(
                    f"line {line}: {name} の結果は "
                    f"{_PATTERN_RESULT_LIMIT} 件までです"
                )
            matches = [found.group() for found in found_matches]
            if name in (
                "pattern_has_at_least",
                "pattern_has_at_most",
                "pattern_has_exactly",
            ):
                assert limit is not None
                if name == "pattern_has_at_least":
                    return len(matches) >= limit
                if name == "pattern_has_at_most":
                    return len(matches) <= limit
                return len(matches) == limit
            if name == "pattern_sort_matches":
                return sorted(matches)
            if name == "pattern_reverse_matches":
                return matches[::-1]
            if name in (
                "pattern_matches_min_length",
                "pattern_matches_max_length",
            ):
                assert limit is not None
                if name == "pattern_matches_min_length":
                    return [
                        match for match in matches if len(match) >= limit
                    ]
                return [
                    match for match in matches if len(match) <= limit
                ]
            if name in ("pattern_gaps", "pattern_gap_lengths"):
                gaps = [
                    text[found_matches[index].end() : found_matches[index + 1].start()]
                    for index in range(len(found_matches) - 1)
                ]
                if name == "pattern_gaps":
                    return gaps
                return [len(gap) for gap in gaps]
            if name in ("pattern_before_last", "pattern_after_last"):
                if not found_matches:
                    return text if name == "pattern_before_last" else ""
                last_match = found_matches[-1]
                if name == "pattern_before_last":
                    return text[: last_match.start()]
                return text[last_match.end() :]
            group_number = self._pattern_group_number(
                pattern, group_value, name, line
            )
            return [
                found.group(group_number) or ""
                for found in found_matches
            ]
        if name in (
            "pattern_matches_are_unique",
            "pattern_all_matches_same",
            "pattern_longest_matches",
            "pattern_shortest_matches",
            "pattern_matches_of_length",
            "pattern_matches_containing",
            "pattern_matches_starting_with",
            "pattern_matches_ending_with",
            "pattern_mask_first",
            "pattern_mask_last",
            "pattern_remove_lines_without_matching",
            "pattern_line_numbers_matching",
            "pattern_average_match_length",
        ):
            # 🔎 重複が無いかと全部同じかは、一致が 0 件・1 件でも
            # true にする。最長・最短は同点の全件を現れた順に
            # 返し、重複も残す。長さ・部分・接頭辞・接尾辞での
            # 抽出は現れた順を保つ。最初・最後のマスクは一致が
            # 無ければそのままで、空の部分への一致もそのまま残す。
            # 行は split_lines と同じ分け方で、行番号は 1 始まり。
            # 平均は一致が無ければ 0.0 にする。
            if name in (
                "pattern_remove_lines_without_matching",
                "pattern_line_numbers_matching",
            ):
                lines = self._split_lines(text)
                if name == "pattern_remove_lines_without_matching":
                    return "\n".join(
                        line_text
                        for line_text in lines
                        if pattern.search(line_text) is not None
                    )
                result = [
                    number
                    for number, line_text in enumerate(lines, 1)
                    if pattern.search(line_text) is not None
                ]
                if len(result) > _PATTERN_RESULT_LIMIT:
                    raise AslRuntimeError(
                        f"line {line}: {name} の結果は "
                        f"{_PATTERN_RESULT_LIMIT} 件までです"
                    )
                return result
            found_matches = list(pattern.finditer(text))
            if len(found_matches) > _PATTERN_RESULT_LIMIT:
                raise AslRuntimeError(
                    f"line {line}: {name} の結果は "
                    f"{_PATTERN_RESULT_LIMIT} 件までです"
                )
            matches = [found.group() for found in found_matches]
            if name == "pattern_matches_are_unique":
                return len(set(matches)) == len(matches)
            if name == "pattern_all_matches_same":
                return len(set(matches)) <= 1
            if name in (
                "pattern_longest_matches",
                "pattern_shortest_matches",
            ):
                if not matches:
                    return []
                lengths = [len(match) for match in matches]
                target = (
                    max(lengths)
                    if name == "pattern_longest_matches"
                    else min(lengths)
                )
                return [
                    match for match in matches if len(match) == target
                ]
            if name == "pattern_matches_of_length":
                assert limit is not None
                return [
                    match for match in matches if len(match) == limit
                ]
            if name in (
                "pattern_matches_containing",
                "pattern_matches_starting_with",
                "pattern_matches_ending_with",
            ):
                needle = values[2]
                assert isinstance(needle, str)
                if name == "pattern_matches_containing":
                    return [
                        match for match in matches if needle in match
                    ]
                if name == "pattern_matches_starting_with":
                    return [
                        match
                        for match in matches
                        if match.startswith(needle)
                    ]
                return [
                    match for match in matches if match.endswith(needle)
                ]
            if name == "pattern_average_match_length":
                if not matches:
                    return 0.0
                return sum(len(match) for match in matches) / len(matches)
            if not found_matches:
                return text
            found = (
                found_matches[0]
                if name == "pattern_mask_first"
                else found_matches[-1]
            )
            return (
                text[: found.start()]
                + mask * len(found.group())
                + text[found.end() :]
            )
        if name in (
            "pattern_has_empty_match",
            "pattern_has_nonempty_match",
            "pattern_matches_not_containing",
            "pattern_matches_not_starting_with",
            "pattern_matches_not_ending_with",
            "pattern_count_unique_matches",
            "pattern_median_match_length",
            "pattern_first_match_length",
            "pattern_last_match_length",
            "pattern_line_numbers_without_matching",
            "pattern_mask_nth",
            "pattern_wrap_first_match",
            "pattern_wrap_last_match",
        ):
            # 🔎 空の部分への一致と空でない一致があるかを分けて
            # 確かめる。部分・接頭辞・接尾辞に合わない一致の
            # 抽出は現れた順を保ち、空の文字列を指定すると
            # どの一致にも合うため結果は空になる。種類数は
            # 重複を除いた件数、中央値は偶数件なら真ん中の
            # 2 件の平均で、一致が無ければ 0.0。最初・最後の
            # 長さは一致が無ければ -1（空の部分への一致の 0 と
            # 区別する）。行番号は 1 始まりで split_lines と
            # 同じ分け方。n 番目のマスクと最初・最後の囲みは
            # 対象の一致が無ければそのまま返す。
            if name == "pattern_line_numbers_without_matching":
                lines = self._split_lines(text)
                result = [
                    number
                    for number, line_text in enumerate(lines, 1)
                    if pattern.search(line_text) is None
                ]
                if len(result) > _PATTERN_RESULT_LIMIT:
                    raise AslRuntimeError(
                        f"line {line}: {name} の結果は "
                        f"{_PATTERN_RESULT_LIMIT} 件までです"
                    )
                return result
            found_matches = list(pattern.finditer(text))
            if len(found_matches) > _PATTERN_RESULT_LIMIT:
                raise AslRuntimeError(
                    f"line {line}: {name} の結果は "
                    f"{_PATTERN_RESULT_LIMIT} 件までです"
                )
            matches = [found.group() for found in found_matches]
            if name == "pattern_has_empty_match":
                return any(match == "" for match in matches)
            if name == "pattern_has_nonempty_match":
                return any(match != "" for match in matches)
            if name in (
                "pattern_matches_not_containing",
                "pattern_matches_not_starting_with",
                "pattern_matches_not_ending_with",
            ):
                needle = values[2]
                assert isinstance(needle, str)
                if name == "pattern_matches_not_containing":
                    return [
                        match for match in matches if needle not in match
                    ]
                if name == "pattern_matches_not_starting_with":
                    return [
                        match
                        for match in matches
                        if not match.startswith(needle)
                    ]
                return [
                    match
                    for match in matches
                    if not match.endswith(needle)
                ]
            if name == "pattern_count_unique_matches":
                return len(set(matches))
            if name == "pattern_median_match_length":
                if not matches:
                    return 0.0
                lengths = sorted(len(match) for match in matches)
                middle = len(lengths) // 2
                if len(lengths) % 2:
                    return float(lengths[middle])
                return (lengths[middle - 1] + lengths[middle]) / 2
            if name in (
                "pattern_first_match_length",
                "pattern_last_match_length",
            ):
                if not matches:
                    return -1
                if name == "pattern_first_match_length":
                    return len(matches[0])
                return len(matches[-1])
            if name == "pattern_mask_nth":
                assert limit is not None
                if limit > len(found_matches):
                    return text
                found = found_matches[limit - 1]
                return (
                    text[: found.start()]
                    + mask * len(found.group())
                    + text[found.end() :]
                )
            if not found_matches:
                return text
            left, right = values[2], values[3]
            assert isinstance(left, str) and isinstance(right, str)
            if len(text) + len(left) + len(right) > _TEXT_RESULT_LIMIT:
                raise AslRuntimeError(
                    f"line {line}: {name} の結果は "
                    f"{_TEXT_RESULT_LIMIT} 文字までです"
                )
            found = (
                found_matches[0]
                if name == "pattern_wrap_first_match"
                else found_matches[-1]
            )
            return (
                text[: found.start()]
                + left
                + found.group()
                + right
                + text[found.end() :]
            )
        if name in (
            "pattern_center_matches",
            "pattern_every_nth_match",
            "pattern_matches_length_between",
            "pattern_nth_from_end_match",
            "pattern_reverse_each_match",
            "pattern_sort_matches_by_length",
            "pattern_wrap_nth_match",
            "pattern_mask_between",
            "pattern_count_empty_matches",
            "pattern_count_nonempty_matches",
            "pattern_max_match_length",
            "pattern_min_match_length",
            "pattern_total_gap_length",
        ):
            # 🔎 中央は奇数件で 1 件・偶数件で 2 件、n 個おきは
            # 最初の一致から数える。長さの範囲は両端を含み、
            # 後ろから n 番目は対象が無ければ空の文字列。一致
            # ごとの反転はその場で文字を逆にし、長さ順は同じ
            # 長さでは現れた順を保つ。n 番目の囲みと範囲の
            # マスクは対象の一致が無ければそのまま返す。長さの
            # 最大・最小は一致が無ければ -1（空の部分への一致の
            # 0 と区別する）。間の部分の合計は最初と最後の外側を
            # 含めず、一致が 1 件以下なら 0。
            found_matches = list(pattern.finditer(text))
            if len(found_matches) > _PATTERN_RESULT_LIMIT:
                raise AslRuntimeError(
                    f"line {line}: {name} の結果は "
                    f"{_PATTERN_RESULT_LIMIT} 件までです"
                )
            matches = [found.group() for found in found_matches]
            if name == "pattern_center_matches":
                if not matches:
                    return []
                middle = len(matches) // 2
                if len(matches) % 2:
                    return [matches[middle]]
                return [matches[middle - 1], matches[middle]]
            if name == "pattern_every_nth_match":
                assert limit is not None
                return matches[::limit]
            if name == "pattern_matches_length_between":
                assert limit is not None and end_limit is not None
                return [
                    match
                    for match in matches
                    if limit <= len(match) <= end_limit
                ]
            if name == "pattern_nth_from_end_match":
                assert limit is not None
                if limit > len(matches):
                    return ""
                return matches[-limit]
            if name == "pattern_sort_matches_by_length":
                return sorted(matches, key=len)
            if name == "pattern_count_empty_matches":
                return sum(1 for match in matches if match == "")
            if name == "pattern_count_nonempty_matches":
                return sum(1 for match in matches if match != "")
            if name in (
                "pattern_max_match_length",
                "pattern_min_match_length",
            ):
                if not matches:
                    return -1
                lengths = [len(match) for match in matches]
                if name == "pattern_max_match_length":
                    return max(lengths)
                return min(lengths)
            if name == "pattern_total_gap_length":
                return sum(
                    found_matches[index].start()
                    - found_matches[index - 1].end()
                    for index in range(1, len(found_matches))
                )
            if name == "pattern_reverse_each_match":
                result = []
                last = 0
                for found in found_matches:
                    result.append(text[last : found.start()])
                    result.append(found.group()[::-1])
                    last = found.end()
                result.append(text[last:])
                return "".join(result)
            if name == "pattern_mask_between":
                assert limit is not None and end_limit is not None
                result = []
                last = 0
                for number, found in enumerate(found_matches, 1):
                    result.append(text[last : found.start()])
                    if limit <= number <= end_limit:
                        result.append(mask * len(found.group()))
                    else:
                        result.append(found.group())
                    last = found.end()
                result.append(text[last:])
                return "".join(result)
            assert limit is not None
            if limit > len(found_matches):
                return text
            left, right = values[3], values[4]
            assert isinstance(left, str) and isinstance(right, str)
            if len(text) + len(left) + len(right) > _TEXT_RESULT_LIMIT:
                raise AslRuntimeError(
                    f"line {line}: {name} の結果は "
                    f"{_TEXT_RESULT_LIMIT} 文字までです"
                )
            found = found_matches[limit - 1]
            return (
                text[: found.start()]
                + left
                + found.group()
                + right
                + text[found.end() :]
            )
        if name in (
            "pattern_first_half_matches",
            "pattern_second_half_matches",
            "pattern_even_index_matches",
            "pattern_odd_index_matches",
            "pattern_matches_longer_than",
            "pattern_matches_shorter_than",
            "pattern_upper_each_match",
            "pattern_lower_each_match",
            "pattern_sort_matches_by_length_desc",
            "pattern_match_length_range",
            "pattern_longest_gap_length",
            "pattern_shortest_gap_length",
            "pattern_average_gap_length",
        ):
            # 🔎 前半・後半は奇数件では真ん中の一致を前半に入れ、
            # 偶数・奇数位置は 0 始まりで数える。長さより長い／
            # 短いは同じ長さを含めない。一致ごとの大文字化・
            # 小文字化はその場で変え、長さの降順は同じ長さでは
            # 現れた順を保つ。長さの幅は一致が無ければ -1（1 件
            # だけなら 0）。間の部分は最初と最後の外側を含めず、
            # 最大・最小は一致が 1 件以下なら -1、平均は 0.0。
            found_matches = list(pattern.finditer(text))
            if len(found_matches) > _PATTERN_RESULT_LIMIT:
                raise AslRuntimeError(
                    f"line {line}: {name} の結果は "
                    f"{_PATTERN_RESULT_LIMIT} 件までです"
                )
            matches = [found.group() for found in found_matches]
            if name in (
                "pattern_first_half_matches",
                "pattern_second_half_matches",
            ):
                middle = (len(matches) + 1) // 2
                if name == "pattern_first_half_matches":
                    return matches[:middle]
                return matches[middle:]
            if name == "pattern_even_index_matches":
                return matches[::2]
            if name == "pattern_odd_index_matches":
                return matches[1::2]
            if name in (
                "pattern_matches_longer_than",
                "pattern_matches_shorter_than",
            ):
                assert limit is not None
                if name == "pattern_matches_longer_than":
                    return [
                        match for match in matches if len(match) > limit
                    ]
                return [
                    match for match in matches if len(match) < limit
                ]
            if name == "pattern_sort_matches_by_length_desc":
                return sorted(matches, key=len, reverse=True)
            if name == "pattern_match_length_range":
                if not matches:
                    return -1
                lengths = [len(match) for match in matches]
                return max(lengths) - min(lengths)
            if name in (
                "pattern_longest_gap_length",
                "pattern_shortest_gap_length",
                "pattern_average_gap_length",
            ):
                gaps = [
                    found_matches[index].start()
                    - found_matches[index - 1].end()
                    for index in range(1, len(found_matches))
                ]
                if not gaps:
                    if name == "pattern_average_gap_length":
                        return 0.0
                    return -1
                if name == "pattern_longest_gap_length":
                    return max(gaps)
                if name == "pattern_shortest_gap_length":
                    return min(gaps)
                return self._sum_statistic(gaps) / len(gaps)
            result = []
            last = 0
            for found in found_matches:
                result.append(text[last : found.start()])
                if name == "pattern_upper_each_match":
                    result.append(found.group().upper())
                else:
                    result.append(found.group().lower())
                last = found.end()
            result.append(text[last:])
            converted = "".join(result)
            if len(converted) > _TEXT_RESULT_LIMIT:
                raise AslRuntimeError(
                    f"line {line}: {name} の結果は "
                    f"{_TEXT_RESULT_LIMIT} 文字までです"
                )
            return converted
        if name in (
            "pattern_first_third_matches",
            "pattern_middle_third_matches",
            "pattern_last_third_matches",
            "pattern_drop_shortest_matches",
            "pattern_drop_longest_matches",
            "pattern_keep_shortest_matches",
            "pattern_keep_longest_matches",
            "pattern_adjacent_match_length_differences",
            "pattern_reverse_sort_range_matches",
            "pattern_count_matches_longer_than",
            "pattern_count_matches_shorter_than",
            "pattern_gap_length_range",
            "pattern_median_gap_length",
        ):
            # 🔎 3 等分は大きさの差が 1 件までで、余りは先の
            # 部分から順に多くする（2 件以下では後の部分が
            # 空）。短い・長い一致の取り除きと保持は、同じ
            # 長さでは最初に現れたものから選び、残りは元の
            # 順、保持したものは短い順・長い順。範囲の降順は
            # 範囲の中だけを文字コード順に並び替える。境界の
            # 件数は同じ長さを含めない。間の部分は最初と
            # 最後の外側を含めず、幅は一致が 1 件以下なら
            # -1、中央値は 0.0（偶数件は真ん中の 2 件の平均）。
            found_matches = list(pattern.finditer(text))
            if len(found_matches) > _PATTERN_RESULT_LIMIT:
                raise AslRuntimeError(
                    f"line {line}: {name} の結果は "
                    f"{_PATTERN_RESULT_LIMIT} 件までです"
                )
            matches = [found.group() for found in found_matches]
            if name in (
                "pattern_first_third_matches",
                "pattern_middle_third_matches",
                "pattern_last_third_matches",
            ):
                base, extra = divmod(len(matches), 3)
                sizes = [
                    base + (1 if index < extra else 0)
                    for index in range(3)
                ]
                starts = [0, sizes[0], sizes[0] + sizes[1]]
                index = (
                    "pattern_first_third_matches",
                    "pattern_middle_third_matches",
                    "pattern_last_third_matches",
                ).index(name)
                return matches[
                    starts[index] : starts[index] + sizes[index]
                ]
            if name in (
                "pattern_drop_shortest_matches",
                "pattern_drop_longest_matches",
                "pattern_keep_shortest_matches",
                "pattern_keep_longest_matches",
            ):
                assert limit is not None
                if limit > len(matches):
                    raise AslRuntimeError(
                        f"line {line}: {name} の個数は 0 から"
                        f"一致の個数（{len(matches)} 個）までで"
                        "書いてください"
                    )
                shortest = name in (
                    "pattern_drop_shortest_matches",
                    "pattern_keep_shortest_matches",
                )
                order = sorted(
                    range(len(matches)),
                    key=lambda i: (
                        len(matches[i])
                        if shortest
                        else -len(matches[i]),
                        i,
                    ),
                )
                if name.startswith("pattern_keep_"):
                    return [matches[i] for i in order[:limit]]
                removed = set(order[:limit])
                return [
                    match
                    for i, match in enumerate(matches)
                    if i not in removed
                ]
            if name == "pattern_adjacent_match_length_differences":
                lengths = [len(match) for match in matches]
                return [
                    abs(lengths[index + 1] - lengths[index])
                    for index in range(len(lengths) - 1)
                ]
            if name == "pattern_reverse_sort_range_matches":
                assert limit is not None and end_limit is not None
                if end_limit > len(matches):
                    raise AslRuntimeError(
                        f"line {line}: {name} の終了位置 "
                        f"{end_limit} は範囲外です"
                        f"（一致は {len(matches)} 件です）"
                    )
                changed = list(matches)
                changed[limit:end_limit] = sorted(
                    matches[limit:end_limit], reverse=True
                )
                return changed
            if name in (
                "pattern_count_matches_longer_than",
                "pattern_count_matches_shorter_than",
            ):
                assert limit is not None
                if name == "pattern_count_matches_longer_than":
                    return sum(
                        1 for match in matches if len(match) > limit
                    )
                return sum(
                    1 for match in matches if len(match) < limit
                )
            gaps = [
                found_matches[index].start()
                - found_matches[index - 1].end()
                for index in range(1, len(found_matches))
            ]
            if name == "pattern_gap_length_range":
                if not gaps:
                    return -1
                return max(gaps) - min(gaps)
            if not gaps:
                return 0.0
            ordered = sorted(gaps)
            middle = len(ordered) // 2
            if len(ordered) % 2:
                return float(ordered[middle])
            return self._sum_statistic(
                [ordered[middle - 1], ordered[middle]]
            ) / 2
        if name == "pattern_named_groups":
            # 🔎 最初の一致の名前付きグループを辞書で返す。一致
            # しなければ空の辞書、一致しなかったグループは空の
            # 文字列にする（pattern_groups と同じ流儀）。
            found = pattern.search(text)
            if found is None:
                return {}
            return {
                key: "" if value is None else value
                for key, value in found.groupdict().items()
            }
        if name == "pattern_group":
            # 🔎 最初の一致から、番号（0 は全体）か名前で指定した
            # グループだけを取り出す。一致しない場合と、任意の
            # グループが一致しなかった場合は空の文字列にする。
            group_number = self._pattern_group_number(
                pattern, group_value, name, line
            )
            found = pattern.search(text)
            if found is None:
                return ""
            return found.group(group_number) or ""
        if name == "pattern_lines_matching":
            # 🔎 改行で分けた行のうち、どこかに一致する行だけを
            # 返す。分け方は split_lines と同じで、最後の改行の
            # 後ろに空の行は作らない。
            result = [
                line_text
                for line_text in self._split_lines(text)
                if pattern.search(line_text) is not None
            ]
            if len(result) > _PATTERN_RESULT_LIMIT:
                raise AslRuntimeError(
                    f"line {line}: {name} の結果は "
                    f"{_PATTERN_RESULT_LIMIT} 件までです"
                )
            return result
        if name == "pattern_split_keep":
            # 🔎 一致した部分を区切りとして残しながら分ける。
            # 部分と区切りが交互に並び、空の部分も残す。
            result = []
            last = 0
            for found in pattern.finditer(text):
                result.append(text[last : found.start()])
                result.append(found.group())
                last = found.end()
                if len(result) > _PATTERN_RESULT_LIMIT:
                    raise AslRuntimeError(
                        f"line {line}: {name} の結果は "
                        f"{_PATTERN_RESULT_LIMIT} 件までです"
                    )
            result.append(text[last:])
            if len(result) > _PATTERN_RESULT_LIMIT:
                raise AslRuntimeError(
                    f"line {line}: {name} の結果は "
                    f"{_PATTERN_RESULT_LIMIT} 件までです"
                )
            return result
        if name in ("pattern_split", "pattern_split_limit"):
            # 🔎 一致した部分を区切りにして分ける。空の部分も残す
            # （split と同じ）。グループの中身は結果に入れない
            # （re.split は入れてしまうため、一致位置から分ける）。
            # pattern_split_limit は件数の上限までで分け、残りは
            # 最後の要素にそのまま残す。
            result = []
            last = 0
            for found in pattern.finditer(text):
                if limit is not None and len(result) >= limit - 1:
                    break
                result.append(text[last : found.start()])
                last = found.end()
            result.append(text[last:])
            if len(result) > _PATTERN_RESULT_LIMIT:
                raise AslRuntimeError(
                    f"line {line}: {name} の結果は "
                    f"{_PATTERN_RESULT_LIMIT} 件までです"
                )
            return result
        if name in ("pattern_remove_first", "pattern_remove_last"):
            # 🔎 最初・最後の一致だけを取り除く。
            return self._pattern_replace(
                pattern,
                text,
                "",
                name,
                line,
                1 if name == "pattern_remove_first" else None,
                last=name == "pattern_remove_last",
            )
        if name == "pattern_wrap_matches":
            # 🔎 一致した部分を、指定した文字列で前後から囲む。
            # 空の部分への一致も囲む。結果は文字列の上限まで。
            left, right = values[2], values[3]
            assert isinstance(left, str) and isinstance(right, str)
            result = []
            total = 0
            last = 0
            for found in pattern.finditer(text):
                chunk = (
                    text[last : found.start()]
                    + left
                    + found.group()
                    + right
                )
                total += len(chunk)
                if total > _TEXT_RESULT_LIMIT:
                    raise AslRuntimeError(
                        f"line {line}: {name} の結果は "
                        f"{_TEXT_RESULT_LIMIT} 文字までです"
                    )
                result.append(chunk)
                last = found.end()
            tail = text[last:]
            if total + len(tail) > _TEXT_RESULT_LIMIT:
                raise AslRuntimeError(
                    f"line {line}: {name} の結果は "
                    f"{_TEXT_RESULT_LIMIT} 文字までです"
                )
            result.append(tail)
            return "".join(result)
        if name == "pattern_remove":
            # 🔎 一致した部分をすべて取り除く。
            return self._pattern_replace(pattern, text, "", name, line)
        if name == "pattern_mask":
            # 🔎 一致した部分を、同じ文字数の伏せる文字に変える。
            # 空の部分への一致はそのまま残す。
            result = []
            last = 0
            for found in pattern.finditer(text):
                result.append(text[last : found.start()])
                result.append(mask * len(found.group()))
                last = found.end()
            result.append(text[last:])
            return "".join(result)
        # 🔎 pattern_replace はすべて、pattern_replace_first は
        # 最初の 1 件、pattern_replace_last は最後の 1 件、
        # pattern_replace_times は指定の回数まで置き換える
        # （回数 0 はそのまま）。pattern_replace_group は各一致の
        # 指定したグループだけを置き換える。
        assert replacement is not None
        if name == "pattern_replace_group":
            return self._pattern_replace_group(
                pattern, text, group_value, replacement, name, line
            )
        times = None
        if name == "pattern_replace_first":
            times = 1
        elif name == "pattern_replace_times":
            times = limit
        return self._pattern_replace(
            pattern,
            text,
            replacement,
            name,
            line,
            times,
            last=name == "pattern_replace_last",
            nth=limit if name == "pattern_replace_nth" else None,
        )

    @staticmethod
    def _pattern_limit(
        name: str, value: object, label: str, minimum: int, line: int
    ) -> int:
        # 🔎 回数・件数は真偽値でない整数で、下限以上だけ認める。
        # 小数の整数値（2.0 のような形）も整数として扱う。
        if (
            not _is_number(value)
            or (isinstance(value, float) and not value.is_integer())
            or value < minimum
        ):
            raise AslRuntimeError(
                f"line {line}: {name} の{label}は"
                f"{minimum} 以上の整数で書いてください"
            )
        return int(value)

    @staticmethod
    def _check_pattern_group_shape(
        name: str, value: object, line: int
    ) -> None:
        # 🔎 グループは 0 以上の整数（0 は一致全体）か、空でない
        # 名前の文字列で書く。真偽値は整数として扱わない。
        if isinstance(value, str):
            if value:
                return
        elif _is_number(value) and (
            not isinstance(value, float) or value.is_integer()
        ) and value >= 0:
            return
        raise AslRuntimeError(
            f"line {line}: {name} のグループは "
            "0 以上の整数か名前で書いてください"
        )

    @staticmethod
    def _pattern_group_number(
        pattern: re.Pattern[str], value: object, name: str, line: int
    ) -> int:
        # 🔎 番号か名前で書かれたグループを番号へ直す。パターンに
        # 無いグループは、一致が無くても先に知らせる。
        if isinstance(value, str):
            if value in pattern.groupindex:
                return pattern.groupindex[value]
        elif _is_number(value) and int(value) <= pattern.groups:
            return int(value)
        raise AslRuntimeError(
            f"line {line}: {name} に対応するグループがありません"
        )

    def _compile_pattern(
        self,
        name: str,
        value: object,
        flag_values: list[object],
        line: int,
        end_anchor: bool = False,
    ) -> re.Pattern[str]:
        # 🔎 パターンと指定を確かめてから組み立てる。空のパターン、
        # 長すぎるパターン、知らない指定、重すぎる形は、探し始める
        # 前に行番号付きの日本語エラーで止める。
        if not isinstance(value, str):
            raise AslRuntimeError(
                f"line {line}: {name} のパターンは"
                "文字列で書いてください"
            )
        if not value:
            raise AslRuntimeError(
                f"line {line}: {name} のパターンは空にできません"
            )
        if len(value) > _PATTERN_LIMIT:
            raise AslRuntimeError(
                f"line {line}: {name} のパターンは "
                f"{_PATTERN_LIMIT} 文字までです"
            )
        flags = 0
        if flag_values:
            flag_text = flag_values[0]
            if not isinstance(flag_text, str):
                raise AslRuntimeError(
                    f"line {line}: {name} の指定は"
                    "文字列で書いてください"
                )
            known = {"i": re.IGNORECASE, "m": re.MULTILINE, "s": re.DOTALL}
            for char in flag_text:
                if char not in known:
                    raise AslRuntimeError(
                        f"line {line}: {name} の指定 '{char}' は"
                        "使えません（i / m / s だけです）"
                    )
                if flags & known[char]:
                    raise AslRuntimeError(
                        f"line {line}: {name} の指定 '{char}' が"
                        "重なっています"
                    )
                flags |= known[char]
        self._check_pattern_weight(value, name, line)
        try:
            compiled = re.compile(value, flags)
        except re.error as error:
            position = (error.pos or 0) + 1
            raise AslRuntimeError(
                f"line {line}: {name} のパターンが正しくありません"
                f"（パターンの {position} 文字目付近: {error.msg}）"
            ) from None
        if not end_anchor:
            return compiled
        # 🔎 末尾で終わる一致だけを探せる形にする。先頭の全体指定
        # （(?i) など）は、その範囲だけに効く形へ直してから包む。
        return re.compile(self._end_anchored_pattern(value), flags)

    @staticmethod
    def _end_anchored_pattern(value: str) -> str:
        # 🔎 パターン全体を 1 つのまとまりにして、文字列の末尾で
        # 終わることを求める。コメントと全体指定が先頭にある形も、
        # 意味を変えずに包めるようにする。
        prefix = ""
        rest = value
        while rest.startswith("(?#"):
            end = rest.find(")")
            if end == -1:
                break
            prefix += rest[: end + 1]
            rest = rest[end + 1 :]
        flag_chars: list[str] = []
        while True:
            found = re.match(r"\(\?([aiLmsux]+)\)", rest)
            if found is None:
                break
            for char in found.group(1):
                if char not in flag_chars:
                    flag_chars.append(char)
            rest = rest[found.end() :]
        if flag_chars:
            rest = f"(?{''.join(flag_chars)}:{rest})"
        return f"{prefix}(?:{rest})\\Z"

    @classmethod
    def _check_pattern_weight(
        cls, pattern: str, name: str, line: int
    ) -> None:
        # 🔎 終わらなくなるほど重い形を、探し始める前に止める。
        # 2 回以上繰り返すグループの中に繰り返しや選択肢（|）が
        # ある形（(a+)+ や (a|aa)+ など）は、一致しない文字列で
        # 試し方が爆発的に増えるため受け付けない。0 回か 1 回の
        # グループ（([0-9]+)? など）は爆発しないため認める。
        # 後方参照と先読み・
        # 後読みも、重さと分かりにくさから受け付けない。繰り返し
        # 回数の上限もここで確かめる。形そのものの誤り（括弧の
        # 対応違いなど）は組み立て時のエラーに任せる。
        # 💡 グループごとに「中に繰り返しがあるか」「中に選択肢が
        # あるか」を覚え、閉じたグループへ繰り返しが付いた時点で
        # 中身を確かめる。入れ子の内側の情報は外側へも伝える。
        stack: list[list[bool]] = [[False, False]]
        last_group: list[bool] | None = None
        quantified = False
        position = 0
        while position < len(pattern):
            char = pattern[position]
            if char == "\\":
                following = pattern[position + 1 : position + 2]
                if following and following in "123456789":
                    raise AslRuntimeError(
                        f"line {line}: {name} のパターンでは"
                        "後方参照（\\1 など）は使えません"
                    )
                last_group = None
                quantified = False
                position += 2
                continue
            if char == "[":
                position = cls._skip_character_class(pattern, position)
                last_group = None
                quantified = False
                continue
            if char == "(":
                position, opened = cls._pattern_group_open(
                    pattern, position, name, line
                )
                if opened:
                    stack.append([False, False])
                last_group = None
                quantified = False
                continue
            if char == ")":
                closed = stack.pop() if len(stack) > 1 else [False, False]
                # 💡 内側の繰り返し・選択肢は、外側のグループの
                # 中身としても数える（((a+))+ も止めるため）。
                stack[-1][0] = stack[-1][0] or closed[0]
                stack[-1][1] = stack[-1][1] or closed[1]
                last_group = closed
                quantified = False
                position += 1
                continue
            if char == "|":
                stack[-1][1] = True
                last_group = None
                quantified = False
                position += 1
                continue
            if char in "*+?":
                if quantified and char in "+?":
                    # 💡 繰り返しの後ろの +（所有格）と ?（控えめ）は
                    # 繰り返しそのものではなく、付け足しの指定。
                    position += 1
                    continue
                if char in "*+":
                    cls._check_quantified_group(last_group, name, line)
                stack[-1][0] = True
                quantified = True
                position += 1
                continue
            if char == "{":
                bounds = re.match(
                    r"\{([0-9]*)(?:,([0-9]*))?\}", pattern[position:]
                )
                if bounds is not None and (
                    bounds.group(1) or bounds.group(2)
                ):
                    for bound in bounds.groups():
                        if bound and int(bound) > _PATTERN_REPEAT_LIMIT:
                            raise AslRuntimeError(
                                f"line {line}: {name} のパターンの"
                                "繰り返し回数は "
                                f"{_PATTERN_REPEAT_LIMIT} までです"
                            )
                    # 💡 上限が 1 回までの繰り返し（{0,1} や {1}）は
                    # 重さが爆発しないため、グループの中身は問わない。
                    upper = bounds.group(2)
                    if "," in bounds.group(0):
                        repeats = int(upper) if upper else None
                    else:
                        repeats = int(bounds.group(1))
                    if repeats is None or repeats > 1:
                        cls._check_quantified_group(
                            last_group, name, line
                        )
                    stack[-1][0] = True
                    quantified = True
                    position += bounds.end()
                    continue
            last_group = None
            quantified = False
            position += 1

    @staticmethod
    def _check_quantified_group(
        group: list[bool] | None, name: str, line: int
    ) -> None:
        # 🔎 2 回以上繰り返す相手がグループで、その中に繰り返しや
        # 選択肢がある形は止める（重さの爆発を防ぐため）。
        if group is not None and (group[0] or group[1]):
            raise AslRuntimeError(
                f"line {line}: {name} のパターンは重すぎるため"
                "使えません（2 回以上繰り返すグループの中に"
                "繰り返しや | は書けません）"
            )

    @staticmethod
    def _skip_character_class(pattern: str, position: int) -> int:
        # 🔎 [abc] の中は文字そのものとして読む（中の * や | は
        # 繰り返し・選択肢ではない）。先頭の ] は文字として扱う。
        position += 1
        if pattern[position : position + 1] == "^":
            position += 1
        if pattern[position : position + 1] == "]":
            position += 1
        while position < len(pattern):
            if pattern[position] == "\\":
                position += 2
                continue
            if pattern[position] == "]":
                return position + 1
            position += 1
        return position

    @staticmethod
    def _pattern_group_open(
        pattern: str, position: int, name: str, line: int
    ) -> tuple[int, bool]:
        # 🔎 グループの始まりを読む。戻り値は次の位置と、閉じ括弧を
        # 待つグループかどうか。先読み・後読み・後方参照・条件分岐は
        # 受け付けず、(?i) のような指定だけの形はグループにしない。
        rest = pattern[position:]
        for prefix, label in (
            ("(?=", "先読み（(?=...)）"),
            ("(?!", "先読み（(?!...)）"),
            ("(?<=", "後読み（(?<=...)）"),
            ("(?<!", "後読み（(?<!...)）"),
            ("(?P=", "後方参照（(?P=...)）"),
            ("(?(", "条件分岐（(?(...)...)）"),
        ):
            if rest.startswith(prefix):
                raise AslRuntimeError(
                    f"line {line}: {name} のパターンでは"
                    f"{label}は使えません"
                )
        if rest.startswith("(?#"):
            # 💡 コメントは閉じ括弧まで読み飛ばす。
            end = pattern.find(")", position)
            return (len(pattern) if end == -1 else end + 1), False
        flags_only = re.match(r"\(\?[aiLmsux-]+\)", rest)
        if flags_only is not None:
            return position + flags_only.end(), False
        for prefix in ("(?:", "(?>", "(?P<", "(?<"):
            if rest.startswith(prefix):
                if prefix in ("(?P<", "(?<"):
                    end = pattern.find(">", position)
                    if end == -1:
                        return len(pattern), True
                    return end + 1, True
                return position + len(prefix), True
        scoped = re.match(r"\(\?[aiLmsux-]+:", rest)
        if scoped is not None:
            return position + scoped.end(), True
        return position + 1, True

    def _pattern_replace(
        self,
        pattern: re.Pattern[str],
        text: str,
        replacement: str,
        name: str,
        line: int,
        times: int | None = None,
        last: bool = False,
        nth: int | None = None,
        range_start: int | None = None,
        range_end: int | None = None,
    ) -> str:
        # 🔎 置き換える文字列では $0 が一致全体、$1 / ${1} が
        # グループ、${名前} が名前付きグループ、$$ が $ そのもの。
        # それ以外の $ は書き間違いとして止める（一致が無くても
        # 先に確かめる）。結果は文字列の上限までにする。times が
        # あれば左からその回数までだけ置き換える（0 はそのまま）。
        # last の場合は最後の一致だけ、nth の場合は n 番目の
        # 一致だけ、range_start / range_end の場合はその範囲
        # （両端を含む）の一致だけを置き換える。
        pieces = self._replacement_pieces(pattern, replacement, name, line)
        if last:
            found_last: re.Match[str] | None = None
            for found in pattern.finditer(text):
                found_last = found
            if found_last is None:
                return text
            result_text = (
                text[: found_last.start()]
                + self._expanded_replacement(found_last, pieces)
                + text[found_last.end() :]
            )
            if len(result_text) > _TEXT_RESULT_LIMIT:
                raise AslRuntimeError(
                    f"line {line}: {name} の結果は "
                    f"{_TEXT_RESULT_LIMIT} 文字までです"
                )
            return result_text
        result: list[str] = []
        total = 0
        last = 0
        done = 0
        for found in pattern.finditer(text):
            if times is not None and done >= times:
                break
            done += 1
            selected = True
            if nth is not None and done != nth:
                selected = False
            if range_start is not None and not (
                range_start <= done <= (range_end or done)
            ):
                selected = False
            chunk = text[last : found.start()] + (
                self._expanded_replacement(found, pieces)
                if selected
                else found.group()
            )
            total += len(chunk)
            if total > _TEXT_RESULT_LIMIT:
                raise AslRuntimeError(
                    f"line {line}: {name} の結果は "
                    f"{_TEXT_RESULT_LIMIT} 文字までです"
                )
            result.append(chunk)
            last = found.end()
        tail = text[last:]
        if total + len(tail) > _TEXT_RESULT_LIMIT:
            raise AslRuntimeError(
                f"line {line}: {name} の結果は "
                f"{_TEXT_RESULT_LIMIT} 文字までです"
            )
        result.append(tail)
        return "".join(result)

    def _pattern_replace_group(
        self,
        pattern: re.Pattern[str],
        text: str,
        group_value: object,
        replacement: str,
        name: str,
        line: int,
    ) -> str:
        # 🔎 各一致の中で、指定したグループの部分だけを置き換える。
        # 置き換える文字列の $1 などは一致全体を基準にし、任意の
        # グループが一致しなかった一致はそのまま残す。グループ 0
        # （一致全体）を指定した場合は通常の置換と同じになる。
        group_number = self._pattern_group_number(
            pattern, group_value, name, line
        )
        pieces = self._replacement_pieces(pattern, replacement, name, line)
        result: list[str] = []
        total = 0
        last = 0
        for found in pattern.finditer(text):
            start, end = found.span(group_number)
            if start == -1:
                continue
            chunk = text[last:start] + self._expanded_replacement(
                found, pieces
            )
            total += len(chunk)
            if total > _TEXT_RESULT_LIMIT:
                raise AslRuntimeError(
                    f"line {line}: {name} の結果は "
                    f"{_TEXT_RESULT_LIMIT} 文字までです"
                )
            result.append(chunk)
            last = end
        tail = text[last:]
        if total + len(tail) > _TEXT_RESULT_LIMIT:
            raise AslRuntimeError(
                f"line {line}: {name} の結果は "
                f"{_TEXT_RESULT_LIMIT} 文字までです"
            )
        result.append(tail)
        return "".join(result)

    @staticmethod
    def _expanded_replacement(
        found: re.Match[str], pieces: list[str | int]
    ) -> str:
        # 🔎 $1 などの部分を、その一致のグループの中身へ直す。
        # 一致しなかったグループは空の文字列にする。
        return "".join(
            piece
            if isinstance(piece, str)
            else (found.group(piece) or "")
            for piece in pieces
        )

    @staticmethod
    def _replacement_pieces(
        pattern: re.Pattern[str],
        replacement: str,
        name: str,
        line: int,
    ) -> list[str | int]:
        # 🔎 置き換える文字列を、文字そのものとグループ番号の並びに
        # 分ける。無いグループを指す $ はここで止める。
        pieces: list[str | int] = []
        position = 0
        while position < len(replacement):
            char = replacement[position]
            if char != "$":
                pieces.append(char)
                position += 1
                continue
            following = replacement[position + 1 : position + 2]
            if following == "$":
                pieces.append("$")
                position += 2
                continue
            if following == "{":
                end = replacement.find("}", position + 2)
                if end == -1:
                    raise AslRuntimeError(
                        f"line {line}: {name} の置き換える文字列の "
                        "${...} が閉じていません"
                    )
                key = replacement[position + 2 : end]
                if key.isascii() and key.isdigit():
                    number = int(key) if len(key) <= 9 else -1
                    if number < 0 or number > pattern.groups:
                        raise AslRuntimeError(
                            f"line {line}: {name} の置き換える文字列の "
                            f"${{{key}}} に対応するグループがありません"
                        )
                    pieces.append(number)
                elif key in pattern.groupindex:
                    pieces.append(pattern.groupindex[key])
                else:
                    raise AslRuntimeError(
                        f"line {line}: {name} の置き換える文字列の "
                        f"${{{key}}} に対応するグループがありません"
                    )
                position = end + 1
                continue
            if following and following in "0123456789":
                number = int(following)
                if number > pattern.groups:
                    raise AslRuntimeError(
                        f"line {line}: {name} の置き換える文字列の "
                        f"${number} に対応するグループがありません"
                    )
                pieces.append(number)
                position += 2
                continue
            raise AslRuntimeError(
                f"line {line}: {name} の置き換える文字列では "
                "$ の後ろに数字か {名前} か $ を書いてください"
            )
        return pieces
