# 🍳 組み込みレシピの振り分け
# Evaluator のミックスインとして使う。単体では使わない。
# メソッド本文は分割前の evaluator.py からそのまま移した。


import re
import unicodedata

from ._evaluator_arity import _BUILTIN_ARITY
from ._evaluator_builtin_groups import (
    _COLLECTION_BUILTINS,
    _DATE_BUILTINS,
    _ENCODING_BUILTINS,
    _FILE_BUILTINS,
    _LIST_BUILTINS,
    _PATTERN_BUILTINS,
    _RANDOM_BUILTINS,
    _STATISTICS_BUILTINS,
    _TYPE_BUILTINS,
)
from ._evaluator_common import _TEXT_RESULT_LIMIT, AslRuntimeError, Environment
from .ast import CallExpr
from .suggestions import suggestion as _suggestion


class _BuiltinMixin:
    """🍳 組み込みレシピの振り分け。Evaluator のミックスインとして使う。"""

    def _builtin(self, call: CallExpr, env: Environment) -> object:
        arity = _BUILTIN_ARITY[call.name]
        if isinstance(arity, str) and arity.endswith("+"):
            # 🧾 format は書式文字列 1 個以上、join_path はパスの
            # 部分 2 個以上ならいくつでもよい。
            minimum = int(arity[:-1])
            if len(call.arguments) < minimum:
                raise AslRuntimeError(
                    f"line {call.line}: {call.name} の引数は "
                    f"{minimum} 個以上ですが、"
                    f"{len(call.arguments)} 個渡されています"
                )
        else:
            allowed = arity if isinstance(arity, tuple) else (arity,)
            if len(call.arguments) not in allowed:
                expected = " 個か ".join(str(count) for count in allowed)
                raise AslRuntimeError(
                    f"line {call.line}: {call.name} の引数は "
                    f"{expected} 個ですが、"
                    f"{len(call.arguments)} 個渡されています"
                )
        values = [self._value(argument, env) for argument in call.arguments]
        line = call.line
        name = call.name

        if name == "args":
            # ⌨️ 引数は文字列のリストで返す。呼び出すたびに新しい
            # リストにする（push や要素の書き換えが次に受け取る
            # 引数へ届かない）。
            return list(self._arguments)
        if name in ("env", "has_env"):
            return self._env_builtin(name, values, line)
        if name == "wait":
            return self._wait_builtin(values[0], line)
        if name in _TYPE_BUILTINS:
            return self._type_builtin(name, values[0])
        if name == "format":
            return self._format_builtin(values, line)
        if name == "count":
            # 🔤 要素数・文字数・組の数は同じ count で数える。
            if isinstance(values[0], (list, str, dict)):
                return len(values[0])
            raise AslRuntimeError(
                f"line {line}: count に渡せるのは"
                "リストか文字列か辞書だけです"
            )
        if name in ("keys", "values", "has", "remove"):
            # 📖 キーは入れた順に並ぶ。keys / values は新しいリストで
            # 返す（元の辞書を変えても、返したリストは変わらない）。
            target = self._require_dict(values[0], line, name)
            if name == "keys":
                return list(target.keys())
            if name == "values":
                return list(target.values())
            key = self._require_key(values[1], line, name)
            if name == "has":
                return key in target
            # 📖 remove は取り除いた値を返す（pop と同じ流儀）。
            if key not in target:
                raise AslRuntimeError(
                    f"line {line}: キー '{key}' は辞書にありません"
                    f"{_suggestion(key, target)}"
                )
            return target.pop(key)
        if name in ("push", "pop"):
            target = self._require_list(values[0], line, name)
            if name == "push":
                # 🧺 末尾へ足して、更新後のリストそのものを返す
                # （文としても式としても使える）。
                target.append(values[1])
                return target
            # 🧺 pop は末尾の要素を取り除いて返す。
            if not target:
                raise AslRuntimeError(
                    f"line {line}: 空のリストから pop はできません"
                )
            return target.pop()
        if name in _FILE_BUILTINS:
            result = self._file_builtin(name, values, line)
            if name in (
                "read_file",
                "read_lines",
                "write_file",
                "append_file",
                "write_lines",
                "append_lines",
                "append_line",
            ):
                # 📁 ファイルの中身と書いた内容はそのまま返す
                # （パスの区切りとして書き換えない）。
                return result
            # 📁 パスの文字列は OS によらず「/」区切りで返す
            # （Windows の「\\」もそろえる。入力はどちらでも読める）。
            return self._normalize_path_result(result)
        if name in _LIST_BUILTINS:
            return self._list_builtin(name, values, line)
        if name in _STATISTICS_BUILTINS:
            try:
                return self._statistics_builtin(name, values, line)
            except OverflowError:
                # 📈 巨大な値の対数・逆数・2 乗などで生じる
                # あふれを、行番号付き日本語エラーへそろえる。
                raise AslRuntimeError(
                    f"line {line}: 計算結果が大きすぎます"
                ) from None
        if name in _COLLECTION_BUILTINS:
            return self._collection_builtin(name, values, line)
        if name in (
            "parse_json",
            "to_json",
            "is_valid_json",
            "format_json",
            "minify_json",
            "to_json_pretty",
            "parse_json_lines",
            "to_json_lines",
            "is_valid_json_lines",
            "sort_json",
            "to_json_sorted",
            "json_keys",
        ):
            return self._json_builtin(name, values, line)
        if name in (
            "parse_csv",
            "to_csv",
            "parse_csv_records",
            "to_csv_records",
            "is_valid_csv",
            "csv_header",
            "csv_shape",
        ):
            return self._csv_builtin(name, values, line)
        if name in (
            "csv_to_json",
            "json_to_csv",
            "parse_query_string",
            "to_query_string",
            "parse_key_values",
            "to_key_values",
            "parse_markdown_table",
            "to_markdown_table",
            "is_valid_query_string",
            "is_valid_key_values",
            "is_valid_markdown_table",
            "parse_ini",
            "to_ini",
            "is_valid_ini",
            "json_lines_to_json",
            "json_to_json_lines",
            "csv_to_markdown_table",
            "markdown_table_to_csv",
            "format_csv",
            "sort_csv",
            "json_depth",
            "parse_toml",
            "to_toml",
            "is_valid_toml",
            "ini_to_json",
            "json_to_ini",
            "key_values_to_json",
            "json_to_key_values",
            "format_ini",
            "sort_ini",
            "sort_key_values",
            "format_query_string",
            "csv_column",
            "markdown_table_shape",
            "toml_to_json",
            "json_to_toml",
            "format_toml",
            "sort_toml",
            "query_string_to_json",
            "json_to_query_string",
            "markdown_table_to_json",
            "json_to_markdown_table",
            "format_markdown_table",
            "sort_markdown_table",
            "markdown_table_column",
            "transpose_csv",
            "reverse_csv_rows",
            "ini_to_toml",
            "toml_to_ini",
            "query_string_to_key_values",
            "key_values_to_query_string",
            "format_key_values",
            "format_json_lines",
            "sort_json_lines",
            "transpose_markdown_table",
            "reverse_markdown_table_rows",
            "reverse_csv_columns",
            "count_csv_rows",
            "count_markdown_table_rows",
            "ini_sections",
            "csv_to_json_lines",
            "json_lines_to_csv",
            "markdown_table_to_json_lines",
            "json_lines_to_markdown_table",
            "ini_to_csv",
            "csv_to_ini",
            "reverse_json_lines",
            "reverse_key_values",
            "reverse_query_string",
            "count_json_lines",
            "count_ini_keys",
            "ini_key_counts",
            "toml_keys",
            "key_values_to_csv",
            "csv_to_key_values",
            "query_string_to_csv",
            "csv_to_query_string",
            "ini_to_json_lines",
            "json_lines_to_ini",
            "json_lines_keys",
            "markdown_table_header",
            "count_csv_columns",
            "count_markdown_table_columns",
            "count_ini_sections",
            "count_toml_keys",
            "toml_sections",
            "key_values_to_json_lines",
            "json_lines_to_key_values",
            "query_string_to_json_lines",
            "json_lines_to_query_string",
            "toml_to_csv",
            "csv_to_toml",
            "query_string_keys",
            "key_values_keys",
            "toml_section_keys",
            "json_lines_values",
            "count_query_string_pairs",
            "count_key_values",
            "count_toml_sections",
            "ini_to_markdown_table",
            "markdown_table_to_ini",
            "toml_to_markdown_table",
            "markdown_table_to_toml",
            "key_values_to_markdown_table",
            "markdown_table_to_key_values",
            "query_string_to_markdown_table",
            "markdown_table_to_query_string",
            "toml_to_json_lines",
            "json_lines_to_toml",
            "ini_section_keys",
            "toml_key_counts",
            "count_toml_entries",
            "key_values_to_toml",
            "toml_to_key_values",
            "query_string_to_toml",
            "toml_to_query_string",
            "ini_section_values",
            "toml_section_values",
            "query_string_values",
            "key_values_values",
            "first_third_json_lines",
            "middle_third_json_lines",
            "last_third_json_lines",
            "reverse_sort_range_json_lines",
            "adjacent_json_line_length_differences",
        ):
            return self._data_format_builtin(name, values, line)
        if name in _PATTERN_BUILTINS:
            return self._pattern_builtin(name, values, line)
        if name in _ENCODING_BUILTINS:
            return self._encoding_builtin(name, values, line)
        if name in _DATE_BUILTINS:
            return self._date_builtin(name, values, line)
        if name in (
            "floor",
            "ceil",
            "trunc",
            "round",
            "abs",
            "min",
            "max",
            "sqrt",
            "power",
            "divide_trunc",
            "sign",
            "clamp",
            "between",
            "lerp",
            "inverse_lerp",
            "map_range",
            "gcd",
            "lcm",
            "is_even",
            "is_odd",
            "round_to",
            "factorial",
            "is_prime",
            "divisors",
            "prime_factors",
            "digit_sum",
            "digit_count",
            "is_multiple_of",
            "is_coprime",
            "percent_of",
            "percent_change",
            "increase_by_percent",
            "decrease_by_percent",
            "is_perfect_square",
            "is_perfect_cube",
            "integer_sqrt",
            "next_prime",
            "prev_prime",
            "prime_count",
            "to_base",
            "from_base",
            "digits_of",
            "from_digits",
            "simplify_fraction",
            "percent_to_fraction",
            "compound_percent",
            "is_triangular_number",
            "triangular_number",
            "combinations",
            "permutations",
            "totient",
            "divisor_count",
            "divisor_sum",
            "is_perfect_number",
            "digital_root",
            "reverse_digits",
            "is_palindrome_number",
            "fraction_to_percent",
            "percent_difference",
            "is_abundant_number",
            "is_deficient_number",
            "aliquot_sum",
            "mobius_function",
            "liouville_function",
            "integer_log2",
            "bit_count",
            "bit_length",
            "trailing_zeros",
            "one_bit_ratio",
            "percent_point_change",
            "percent_to_ratio",
            "remaining_percent",
            "is_fibonacci_number",
            "is_harshad_number",
            "is_armstrong_number",
            "is_squarefree",
            "fibonacci_number",
            "catalan_number",
            "double_factorial",
            "primorial",
            "partition_count",
            "ratio_to_percent",
            "percent_of_percent",
            "add_fractions",
            "multiply_fractions",
            "is_pentagonal_number",
            "is_hexagonal_number",
            "is_pronic_number",
            "pentagonal_number",
            "hexagonal_number",
            "lucas_number",
            "bell_number",
            "derangement_count",
            "subtract_fractions",
            "divide_fractions",
            "compare_fractions",
            "percent_to_per_mille",
            "per_mille_to_percent",
            "is_heptagonal_number",
            "is_octagonal_number",
            "is_sphenic_number",
            "heptagonal_number",
            "octagonal_number",
            "tetrahedral_number",
            "lazy_caterer_number",
            "cake_number",
            "percent_to_basis_points",
            "basis_points_to_percent",
            "ratio_to_per_mille",
            "per_mille_to_ratio",
            "per_mille_to_fraction",
            "is_nonagonal_number",
            "is_decagonal_number",
            "is_semiprime_number",
            "nonagonal_number",
            "decagonal_number",
            "square_pyramidal_number",
            "jacobsthal_number",
            "pell_number",
            "ratio_to_basis_points",
            "basis_points_to_ratio",
            "basis_points_to_fraction",
            "fraction_to_per_mille",
            "fraction_to_basis_points",
            "is_hendecagonal_number",
            "is_dodecagonal_number",
            "is_practical_number",
            "hendecagonal_number",
            "dodecagonal_number",
            "pentagonal_pyramidal_number",
            "jacobsthal_lucas_number",
            "pell_lucas_number",
            "ratio_to_parts_per_million",
            "parts_per_million_to_ratio",
            "percent_to_parts_per_million",
            "parts_per_million_to_percent",
            "fraction_to_parts_per_million",
            "is_tridecagonal_number",
            "is_tetradecagonal_number",
            "is_smith_number",
            "tridecagonal_number",
            "tetradecagonal_number",
            "hexagonal_pyramidal_number",
            "tribonacci_number",
            "padovan_number",
            "ratio_to_parts_per_billion",
            "parts_per_billion_to_ratio",
            "percent_to_parts_per_billion",
            "parts_per_billion_to_percent",
            "fraction_to_parts_per_billion",
            "is_pentadecagonal_number",
            "is_hexadecagonal_number",
            "is_happy_number",
            "pentadecagonal_number",
            "hexadecagonal_number",
            "heptagonal_pyramidal_number",
            "perrin_number",
            "motzkin_number",
            "ratio_to_parts_per_trillion",
            "parts_per_trillion_to_ratio",
            "percent_to_parts_per_trillion",
            "parts_per_trillion_to_percent",
            "fraction_to_parts_per_trillion",
            "is_heptadecagonal_number",
            "is_octadecagonal_number",
            "is_composite_number",
            "heptadecagonal_number",
            "octadecagonal_number",
            "octagonal_pyramidal_number",
            "narayana_number",
            "recaman_number",
            "ratio_to_parts_per_quadrillion",
            "parts_per_quadrillion_to_ratio",
            "percent_to_parts_per_quadrillion",
            "parts_per_quadrillion_to_percent",
            "fraction_to_parts_per_quadrillion",
            "is_nonadecagonal_number",
            "is_icosagonal_number",
            "is_powerful_number",
            "nonadecagonal_number",
            "icosagonal_number",
            "nonagonal_pyramidal_number",
            "hofstadter_q_number",
            "integer_partition_number",
            "ratio_to_parts_per_quintillion",
            "parts_per_quintillion_to_ratio",
            "percent_to_parts_per_quintillion",
            "parts_per_quintillion_to_percent",
            "fraction_to_parts_per_quintillion",
            "is_henicosagonal_number",
            "is_docosagonal_number",
            "is_kaprekar_number",
            "henicosagonal_number",
            "docosagonal_number",
            "decagonal_pyramidal_number",
            "derangement_number",
            "euler_up_down_number",
            "ratio_to_parts_per_sextillion",
            "parts_per_sextillion_to_ratio",
            "percent_to_parts_per_sextillion",
            "parts_per_sextillion_to_percent",
            "fraction_to_parts_per_sextillion",
            "pi",
            "e",
            "tau",
            "sin",
            "cos",
            "tan",
            "asin",
            "acos",
            "atan",
            "atan2",
            "hypot",
            "degrees",
            "radians",
            "exp",
            "log",
            "log10",
            "log2",
        ):
            return self._numeric_builtin(name, values, line)
        if name in _RANDOM_BUILTINS:
            return self._random_builtin(name, values, line)
        if name == "number":
            return self._to_number(values[0], line)
        if name == "text":
            # 🔤 表示形式そのままを文字列にする（真偽値は true / false、
            # リストは [1, "卵"] 形式）。文字列はそのまま返す。
            return self._display(values[0])
        if name == "join":
            items = self._require_list(values[0], line, name)
            separator = self._require_string(values[1], line, name)
            return separator.join(self._display(item) for item in items)
        if name == "join_lines":
            # 🔤 行のリストを改行でつなぐ（split_lines の逆）。
            # 最後の行の後ろに改行は付けず、空のリストは空の
            # 文字列。要素に改行が入っていると行の境目が
            # 分からなくなるため知らせる。
            items = self._require_list(values[0], line, name)
            for index, item in enumerate(items, start=1):
                if not isinstance(item, str):
                    raise AslRuntimeError(
                        f"line {line}: join_lines の {index} 番目は"
                        "文字列で書いてください"
                    )
                if "\n" in item or "\r" in item:
                    raise AslRuntimeError(
                        f"line {line}: join_lines の {index} 番目に"
                        "改行は入れられません"
                    )
            result = "\n".join(items)
            if len(result) > _TEXT_RESULT_LIMIT:
                raise AslRuntimeError(
                    f"line {line}: join_lines の結果は "
                    f"{_TEXT_RESULT_LIMIT} 文字までです"
                )
            return result

        if name == "contains" and isinstance(values[0], list):
            # 🧺 リストの contains は、== と同じ比べ方で要素を探す
            # （入れ子のリスト・辞書も中身で比べ、1 と true は別）。
            return any(
                self._equal(item, values[1], set())
                for item in values[0]
            )
        if name == "contains" and not isinstance(values[0], str):
            raise AslRuntimeError(
                f"line {line}: contains に渡せるのは"
                "文字列かリストだけです"
            )

        # 🔤 ここから先は文字列が主役の操作。
        text = self._require_string(values[0], line, name)
        if name == "trim":
            return text.strip()
        if name == "upper":
            return text.upper()
        if name == "lower":
            return text.lower()
        if name == "contains":
            part = self._require_string(values[1], line, name)
            return part in text
        if name == "replace":
            old = self._require_string(values[1], line, name)
            new = self._require_string(values[2], line, name)
            if not old:
                raise AslRuntimeError(
                    f"line {line}: replace の探す文字列は空にできません"
                )
            return text.replace(old, new)
        if name == "slice":
            start = self._slice_position(values[1], line, "開始位置")
            end = self._slice_position(values[2], line, "終了位置")
            if start > end:
                raise AslRuntimeError(
                    f"line {line}: slice の開始位置は終了位置以下で"
                    "書いてください"
                )
            if end > len(text):
                raise AslRuntimeError(
                    f"line {line}: slice の終了位置 {end} は範囲外です"
                    f"（文字は {len(text)} 文字です）"
                )
            # 🔤 終了位置の文字は含めない（添字と同じ 0 始まり）。
            return text[start:end]
        if name == "repeat_text":
            times = self._require_integer(
                values[1], line, name, "回数"
            )
            if times < 0:
                raise AslRuntimeError(
                    f"line {line}: repeat_text の回数は "
                    "0 以上で書いてください"
                )
            if text and times > _TEXT_RESULT_LIMIT // len(text):
                raise AslRuntimeError(
                    f"line {line}: repeat_text の結果は "
                    f"{_TEXT_RESULT_LIMIT} 文字までです"
                )
            return text * times
        if name in ("pad_left", "pad_right", "pad_center"):
            width = self._require_integer(values[1], line, name, "幅")
            if width < 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の幅は "
                    "0 以上で書いてください"
                )
            if width > _TEXT_RESULT_LIMIT:
                raise AslRuntimeError(
                    f"line {line}: {name} の幅は "
                    f"{_TEXT_RESULT_LIMIT} までです"
                )
            fill = " "
            if len(values) == 3:
                if not isinstance(values[2], str):
                    raise AslRuntimeError(
                        f"line {line}: {name} の埋める文字は"
                        "文字列で書いてください"
                    )
                fill = values[2]
                if len(fill) != 1:
                    raise AslRuntimeError(
                        f"line {line}: {name} の埋める文字は "
                        "1 文字で書いてください"
                    )
            # 🔤 幅は表示幅ではなく文字数で数える。すでに幅以上
            # なら切り詰めず、そのまま返す。
            padding = width - len(text)
            if padding <= 0:
                return text
            if name == "pad_left":
                return fill * padding + text
            if name == "pad_right":
                return text + fill * padding
            # 🔤 中央へ埋めるとき、余りが奇数なら右側を 1 文字
            # 多くする（format の中央寄せと同じ）。
            left = padding // 2
            return fill * left + text + fill * (padding - left)
        if name == "split_lines":
            return self._split_lines(text)
        if name in ("starts_with", "ends_with"):
            part = self._require_string(values[1], line, name)
            # 🔤 空の文字列は、どの文字列の先頭・末尾にもある
            # ものとして扱う（contains の空の部分と同じ考え方）。
            if name == "starts_with":
                return text.startswith(part)
            return text.endswith(part)
        if name in ("count_text", "find_text"):
            part = self._require_string(values[1], line, name)
            if not part:
                raise AslRuntimeError(
                    f"line {line}: {name} の探す文字列は"
                    "空にできません"
                )
            # 🔤 出現回数は重ならないように左から数える
            # （"aaa" の中の "aa" は 1 回）。位置は添字と同じ
            # 0 始まりで、無ければ -1 を返す。
            if name == "count_text":
                return text.count(part)
            return text.find(part)
        if name in ("take_text", "drop_text"):
            count = self._require_integer(
                values[1], line, name, "文字数"
            )
            if count < 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の文字数は "
                    "0 以上で書いてください"
                )
            # 🔤 文字数より多く指定したら、ある分だけを返す
            # （リストの take / drop と同じ流儀）。
            if name == "take_text":
                return text[:count]
            return text[count:]
        if name == "split_words":
            # 🔤 空白（半角・全角の空白、タブ、改行）の連続を
            # 区切りにし、前後の空白は読み飛ばす。空白だけの
            # 文字列と空の文字列は、どちらも空のリスト。
            return text.split()
        if name == "wrap_text":
            width = self._require_integer(values[1], line, name, "幅")
            if width < 1:
                raise AslRuntimeError(
                    f"line {line}: wrap_text の幅は "
                    "1 以上で書いてください"
                )
            if width > _TEXT_RESULT_LIMIT:
                raise AslRuntimeError(
                    f"line {line}: wrap_text の幅は "
                    f"{_TEXT_RESULT_LIMIT} までです"
                )
            return self._wrap_text(text, width)
        if name == "count_lines":
            # 🔤 行数は split_lines と同じ分け方で数える
            # （空の文字列は 0 行、最後の改行の後ろに空の行は
            # 作らない）。
            return len(self._split_lines(text))
        if name == "count_words":
            # 🔤 単語数は split_words と同じ分け方で数える
            # （空白だけの文字列は 0 語）。
            return len(text.split())
        if name == "find_last_text":
            part = self._require_string(values[1], line, name)
            if not part:
                raise AslRuntimeError(
                    f"line {line}: find_last_text の探す文字列は"
                    "空にできません"
                )
            # 🔤 最後に見つかった位置（添字と同じ 0 始まり）。
            # 無ければ find_text と同じく -1 を返す。
            return text.rfind(part)
        if name == "replace_times":
            old = self._require_string(values[1], line, name)
            new = self._require_string(values[2], line, name)
            times = self._require_integer(
                values[3], line, name, "回数"
            )
            if not old:
                raise AslRuntimeError(
                    f"line {line}: replace_times の探す文字列は"
                    "空にできません"
                )
            if times < 0:
                raise AslRuntimeError(
                    f"line {line}: replace_times の回数は "
                    "0 以上で書いてください"
                )
            # 🔤 左から重ならないように、指定した回数まで
            # 置き換える。0 回はそのまま、見つかった数より
            # 多い回数はある分だけ置き換える。
            replaced = min(times, text.count(old))
            result_length = len(text) + replaced * (
                len(new) - len(old)
            )
            if result_length > _TEXT_RESULT_LIMIT:
                raise AslRuntimeError(
                    f"line {line}: replace_times の結果は "
                    f"{_TEXT_RESULT_LIMIT} 文字までです"
                )
            return text.replace(old, new, times)
        if name in ("remove_prefix", "remove_suffix"):
            part = self._require_string(values[1], line, name)
            # 🔤 先頭・末尾にその部分があるときだけ取り除く。
            # 無い場合と空の部分は、そのまま返す。
            if name == "remove_prefix":
                return text.removeprefix(part)
            return text.removesuffix(part)
        if name == "trim_left":
            # 🔤 先頭の空白だけを取り除く（trim の片側版）。
            return text.lstrip()
        if name == "trim_right":
            # 🔤 末尾の空白だけを取り除く（trim の片側版）。
            return text.rstrip()
        if name == "indent_lines":
            prefix = self._require_string(values[1], line, name)
            if "\n" in prefix or "\r" in prefix:
                raise AslRuntimeError(
                    f"line {line}: indent_lines の行頭に付ける"
                    "文字列に改行は入れられません"
                )
            # 🔤 空でない行の先頭にだけ付け、空行は空のままに
            # する。改行は LF にそろえ、最後の改行は付けない
            # （split_lines と同じ分け方）。空の文字列はそのまま。
            lines = self._split_lines(text)
            result = "\n".join(
                prefix + entry if entry else entry
                for entry in lines
            )
            if len(result) > _TEXT_RESULT_LIMIT:
                raise AslRuntimeError(
                    f"line {line}: indent_lines の結果は "
                    f"{_TEXT_RESULT_LIMIT} 文字までです"
                )
            return result
        if name == "dedent_lines":
            return self._dedent_lines(text)
        if name == "number_lines":
            # 🔤 行の先頭に「1. 」のような番号を付ける。空行は
            # 番号だけ（末尾の空白は付けない）。改行は LF に
            # そろえ、最後の改行は付けない。空の文字列はそのまま。
            lines = self._split_lines(text)
            result = "\n".join(
                f"{index}. {entry}" if entry else f"{index}."
                for index, entry in enumerate(lines, start=1)
            )
            if len(result) > _TEXT_RESULT_LIMIT:
                raise AslRuntimeError(
                    f"line {line}: number_lines の結果は "
                    f"{_TEXT_RESULT_LIMIT} 文字までです"
                )
            return result
        if name in ("is_blank", "is_digits", "is_letters", "is_palindrome"):
            # 🔤 空白だけか、数字だけか、文字だけか、回文かの判定。
            # 数字は全角を含む十進数字、文字は仮名・漢字・
            # アルファベットなどの文字カテゴリで見る。空の文字列は
            # is_blank と is_palindrome だけ true で、数字だけ・
            # 文字だけとは言わない。回文は大小・空白も含めて
            # そのまま比べる。
            if name == "is_blank":
                return not text.strip()
            if name == "is_digits":
                return bool(text) and all(
                    unicodedata.category(char) == "Nd" for char in text
                )
            if name == "is_letters":
                return bool(text) and all(
                    unicodedata.category(char).startswith("L")
                    for char in text
                )
            return text == text[::-1]
        if name == "capitalize_text":
            # 🔤 先頭の 1 文字だけを大文字にし、残りは変えない
            # （空の文字列はそのまま）。
            return text[:1].upper() + text[1:]
        if name == "title_case":
            # 🔤 空白で区切られた単語ごとに、先頭を大文字・残りを
            # 小文字にする。区切りの空白はそのまま保つ。
            return "".join(
                part
                if part.isspace()
                else part[:1].upper() + part[1:].lower()
                for part in re.split(r"(\s+)", text)
            )
        if name == "swap_case":
            # 🔤 大文字と小文字を入れ替える。
            return text.swapcase()
        if name == "reverse_text":
            # 🔤 文字の並びを逆にする（文字単位。結合文字や
            # 絵文字のつながりは分けられることがある）。
            return text[::-1]
        if name == "collapse_spaces":
            # 🔤 空白（改行や全角空白を含む）の連続を半角空白
            # 1 つにそろえ、前後の空白は取り除く。
            return " ".join(text.split())
        if name == "truncate_text":
            length = self._require_integer(
                values[1], line, name, "文字数"
            )
            if length < 0:
                raise AslRuntimeError(
                    f"line {line}: truncate_text の文字数は "
                    "0 以上で書いてください"
                )
            if length > _TEXT_RESULT_LIMIT:
                raise AslRuntimeError(
                    f"line {line}: truncate_text の文字数は "
                    f"{_TEXT_RESULT_LIMIT} までです"
                )
            marker = "…"
            if len(values) == 3:
                marker = self._require_string(values[2], line, name)
            # 🔤 収まる場合はそのまま返し、超える場合だけ省略
            # 記号を含めて指定の文字数に切り詰める。
            if len(text) <= length:
                return text
            if length < len(marker):
                raise AslRuntimeError(
                    f"line {line}: truncate_text の文字数は省略記号の"
                    "長さ以上で書いてください"
                )
            return text[: length - len(marker)] + marker
        if name in ("ensure_prefix", "ensure_suffix"):
            part = self._require_string(values[1], line, name)
            # 🔤 先頭・末尾にその部分が無ければ付け、あれば
            # そのまま返す（remove_prefix / remove_suffix の逆）。
            # 空の部分は何もしない。
            if name == "ensure_prefix":
                result = text if text.startswith(part) else part + text
            else:
                result = text if text.endswith(part) else text + part
            if len(result) > _TEXT_RESULT_LIMIT:
                raise AslRuntimeError(
                    f"line {line}: {name} の結果は "
                    f"{_TEXT_RESULT_LIMIT} 文字までです"
                )
            return result
        if name in ("snake_case", "camel_case", "kebab_case"):
            # 🔤 空白・記号の区切りと、大文字で始まる単語の境目
            # （HTTPServer のような略語の終わりも含む）で分けた
            # 単語を、識別子の形式へそろえる。単語が無ければ
            # 空の文字列。
            words = self._case_words(text)
            if name == "snake_case":
                return "_".join(word.lower() for word in words)
            if name == "kebab_case":
                return "-".join(word.lower() for word in words)
            if not words:
                return ""
            return words[0].lower() + "".join(
                word[:1].upper() + word[1:].lower()
                for word in words[1:]
            )
        if name == "normalize_text":
            form = "NFC"
            if len(values) == 2:
                form = self._require_string(values[1], line, name)
                if form not in ("NFC", "NFD", "NFKC", "NFKD"):
                    raise AslRuntimeError(
                        f"line {line}: normalize_text の形式は "
                        '"NFC" / "NFD" / "NFKC" / "NFKD" '
                        "のどれかで書いてください"
                    )
            # 🔤 Unicode 正規化で、見た目が同じ文字列の内部の
            # 形をそろえる。省略時は NFC（合成形）。
            return unicodedata.normalize(form, text)
        if name == "strip_accents":
            # 🔤 分解してから結合記号（アクセントや濁点）だけを
            # 取り除き、合成形へ戻す。é は e に、が は か に
            # なる。
            decomposed = unicodedata.normalize("NFKD", text)
            return unicodedata.normalize(
                "NFC",
                "".join(
                    char
                    for char in decomposed
                    if unicodedata.category(char) != "Mn"
                ),
            )
        if name == "squeeze_chars":
            targets = None
            if len(values) == 2:
                targets = self._require_string(values[1], line, name)
                if not targets:
                    raise AslRuntimeError(
                        f"line {line}: squeeze_chars の対象文字は"
                        "空にできません"
                    )
            # 🔤 同じ文字の連続を 1 文字に圧縮する。対象文字を
            # 書いた場合は、その文字の連続だけを圧縮する。
            squeezed: list[str] = []
            for char in text:
                if (
                    squeezed
                    and squeezed[-1] == char
                    and (targets is None or char in targets)
                ):
                    continue
                squeezed.append(char)
            return "".join(squeezed)
        if name == "rotate_text":
            count = self._require_integer(
                values[1], line, name, "回す文字数"
            )
            # 🔤 先頭の文字を末尾へ回す（負の数は逆向き）。
            # 文字数以上の指定は一周した分を差し引く。
            if not text:
                return text
            shift = count % len(text)
            return text[shift:] + text[:shift]
        if name == "split_chunks":
            size = self._require_integer(
                values[1], line, name, "塊の文字数"
            )
            if size < 1:
                raise AslRuntimeError(
                    f"line {line}: split_chunks の塊の文字数は "
                    "1 以上で書いてください"
                )
            if size > _TEXT_RESULT_LIMIT:
                raise AslRuntimeError(
                    f"line {line}: split_chunks の塊の文字数は "
                    f"{_TEXT_RESULT_LIMIT} までです"
                )
            # 🔤 先頭から指定の文字数ずつの塊に分ける。最後の
            # 塊は短くなることがあり、空の文字列は空のリスト。
            return [
                text[start : start + size]
                for start in range(0, len(text), size)
            ]
        if name == "split_sentences":
            # 🔤 文末の記号（。！？.!?）で分けて、記号は文に
            # 残す。数字に挟まれたピリオド（小数点）は文の
            # 区切りにしない。文の前後の空白は取り除き、
            # 空の文字列・空白だけの文字列は空のリスト。
            sentences: list[str] = []
            start = 0
            for index, char in enumerate(text):
                if char not in "。！？.!?":
                    continue
                if (
                    char == "."
                    and 0 < index < len(text) - 1
                    and text[index - 1].isdigit()
                    and text[index + 1].isdigit()
                ):
                    continue
                # 🔤 「...」や「！？」のように文末の記号が続く
                # 場合は、最後の記号までを 1 つの文にする。
                if text[index + 1 : index + 2] in (
                    "。",
                    "！",
                    "？",
                    ".",
                    "!",
                    "?",
                ):
                    continue
                sentence = text[start : index + 1].strip()
                if sentence:
                    sentences.append(sentence)
                start = index + 1
            tail = text[start:].strip()
            if tail:
                sentences.append(tail)
            return sentences
        if name in ("partition_text", "rpartition_text"):
            separator = self._require_string(values[1], line, name)
            if not separator:
                raise AslRuntimeError(
                    f"line {line}: {name} の区切りは"
                    "空にできません"
                )
            # 🔤 区切りの最初（rpartition_text は最後）の場所で
            # [前, 区切り, 後ろ] の 3 つに分ける。区切りが
            # 無ければ、区切りと後ろ（前側の場合は前と区切り）
            # が空の文字列になる。
            if name == "partition_text":
                before, found, after = text.partition(separator)
            else:
                before, found, after = text.rpartition(separator)
            return [before, found, after]
        if name == "is_ascii":
            # 🔤 ASCII の文字だけか。空の文字列は true。
            return text.isascii()
        if name in ("pascal_case", "constant_case"):
            # 🔤 snake_case と同じ単語分けで、単語の先頭を大文字に
            # してつなぐ PascalCase と、大文字を下線でつなぐ
            # CONSTANT_CASE へそろえる。単語が無ければ空の文字列。
            words = self._case_words(text)
            if name == "constant_case":
                return "_".join(word.upper() for word in words)
            return "".join(
                word[:1].upper() + word[1:].lower() for word in words
            )
        if name == "sentence_case":
            # 🔤 前後の空白を取り除き、先頭の文字だけを大文字に、
            # 残りを小文字にそろえる。空の文字列はそのまま。
            stripped = text.strip()
            if not stripped:
                return ""
            return stripped[:1].upper() + stripped[1:].lower()
        if name == "initials":
            separator = ""
            if len(values) == 2:
                separator = self._require_string(values[1], line, name)
            # 🔤 split_words と同じ分け方の各単語の先頭の文字を
            # 大文字にして、区切り（省略時は無し）でつなぐ。
            # 単語が無ければ空の文字列。
            result = separator.join(
                word[:1].upper() for word in text.split()
            )
            if len(result) > _TEXT_RESULT_LIMIT:
                raise AslRuntimeError(
                    f"line {line}: initials の結果は "
                    f"{_TEXT_RESULT_LIMIT} 文字までです"
                )
            return result
        if name in (
            "first_word",
            "last_word",
            "longest_word",
            "shortest_word",
        ):
            # 🔤 split_words と同じ分け方で単語を取り出す。
            # 最長・最短の同点は先に現れた単語、単語が
            # 無ければ空の文字列。
            words = text.split()
            if not words:
                return ""
            if name == "first_word":
                return words[0]
            if name == "last_word":
                return words[-1]
            if name == "longest_word":
                return max(words, key=len)
            return min(words, key=len)
        if name == "char_counts":
            # 🔤 文字ごとの出現回数を、最初に現れた順の辞書で
            # 返す。空の文字列は空の辞書。
            counts: dict[str, int] = {}
            for char in text:
                counts[char] = counts.get(char, 0) + 1
            return counts
        if name == "most_common_char":
            # 🔤 最も多く現れる文字。同点は先に現れた文字で、
            # 空の文字列には対象が無いためエラー。
            if not text:
                raise AslRuntimeError(
                    f"line {line}: most_common_char は空の文字列には"
                    "使えません"
                )
            counts = {}
            for char in text:
                counts[char] = counts.get(char, 0) + 1
            return max(counts, key=lambda char: counts[char])
        if name == "edit_distance":
            other = self._require_string(values[1], line, name)
            # 🔤 1 文字の挿入・削除・置換を 1 手として、相手の
            # 文字列へ変える最少の手数（編集距離）。計算量が
            # 膨らみすぎないよう、長さの積に上限を置く。
            if len(text) * len(other) > _TEXT_RESULT_LIMIT:
                raise AslRuntimeError(
                    f"line {line}: edit_distance は長さの積が "
                    f"{_TEXT_RESULT_LIMIT} までの文字列に使えます"
                )
            previous = list(range(len(other) + 1))
            for index, char in enumerate(text, start=1):
                current = [index]
                for position, other_char in enumerate(other, start=1):
                    current.append(
                        min(
                            previous[position] + 1,
                            current[position - 1] + 1,
                            previous[position - 1]
                            + (char != other_char),
                        )
                    )
                previous = current
            return previous[-1]
        if name in ("contains_any", "contains_all"):
            parts = self._require_list(values[1], line, name)
            checked: list[str] = []
            for part in parts:
                if not isinstance(part, str) or not part:
                    raise AslRuntimeError(
                        f"line {line}: {name} の候補は空でない"
                        "文字列のリストで書いてください"
                    )
                checked.append(part)
            # 🔤 候補のどれか 1 つでも含むか（contains_any）、
            # 全部含むか（contains_all）。候補が空のリストなら
            # 前者は false、後者は true。
            if name == "contains_any":
                return any(part in text for part in checked)
            return all(part in text for part in checked)
        if name in ("dot_case", "train_case"):
            # 🔤 snake_case と同じ単語分けで、小文字を点でつなぐ
            # dot.case と、先頭を大文字にしてハイフンでつなぐ
            # Train-Case へそろえる。単語が無ければ空の文字列。
            words = self._case_words(text)
            if name == "dot_case":
                return ".".join(word.lower() for word in words)
            return "-".join(
                word[:1].upper() + word[1:].lower() for word in words
            )
        if name in ("reverse_words", "sort_words"):
            # 🔤 split_words と同じ分け方の単語を、逆順にして
            # 半角空白でつなぐか、文字コード順のリストで返す。
            # 単語が無ければ空の文字列・空のリスト。
            words = text.split()
            if name == "reverse_words":
                return " ".join(reversed(words))
            return sorted(words)
        if name == "nth_word":
            # 🔤 split_words と同じ分け方の n 番目（1 始まり）の
            # 単語。範囲外は黙って空にせず知らせる。
            number = self._require_integer(
                values[1], line, name, "何番目か"
            )
            words = text.split()
            if not 1 <= number <= len(words):
                raise AslRuntimeError(
                    f"line {line}: nth_word の何番目かは "
                    f"1 から {len(words)} までで書いてください"
                )
            return words[number - 1]
        if name in ("first_line", "last_line"):
            # 🔤 split_lines と同じ分け方の最初・最後の行。
            # 行が無ければ空の文字列。
            lines = self._split_lines(text)
            if not lines:
                return ""
            return lines[0] if name == "first_line" else lines[-1]
        if name in ("word_counts", "most_common_word"):
            # 🔤 単語ごとの出現回数を最初に現れた順の辞書で
            # 返す。最も多い単語の同点は先に現れた単語で、
            # 単語が無ければ対象が無いためエラー。
            counts: dict[str, int] = {}
            for word in text.split():
                counts[word] = counts.get(word, 0) + 1
            if name == "word_counts":
                return counts
            if not counts:
                raise AslRuntimeError(
                    f"line {line}: most_common_word は単語の無い"
                    "文字列には使えません"
                )
            return max(counts, key=lambda word: counts[word])
        if name == "least_common_char":
            # 🔤 最も少なく現れる文字。同点は先に現れた文字で、
            # 空の文字列には対象が無いためエラー。
            if not text:
                raise AslRuntimeError(
                    f"line {line}: least_common_char は空の文字列には"
                    "使えません"
                )
            counts = {}
            for char in text:
                counts[char] = counts.get(char, 0) + 1
            return min(counts, key=lambda char: counts[char])
        if name == "average_word_length":
            # 🔤 split_words と同じ分け方の単語の文字数の平均。
            # 単語が無ければ平均は求められないためエラー。
            words = text.split()
            if not words:
                raise AslRuntimeError(
                    f"line {line}: average_word_length は単語の無い"
                    "文字列には使えません"
                )
            return sum(len(word) for word in words) / len(words)
        if name == "is_anagram":
            # 🔤 文字の並び替えだけで相手になるか。大文字小文字と
            # 空白もそのまま比べる（どちらも空なら true）。
            other = self._require_string(values[1], line, name)
            return sorted(text) == sorted(other)
        if name == "hamming_distance":
            # 🔤 同じ文字数同士で、違う文字になっている位置の数。
            # 文字数が違う場合は比べられないためエラー。
            other = self._require_string(values[1], line, name)
            if len(text) != len(other):
                raise AslRuntimeError(
                    f"line {line}: hamming_distance は同じ文字数の"
                    "文字列同士で書いてください"
                )
            return sum(
                1 for char, other_char in zip(text, other, strict=True)
                if char != other_char
            )
        if name in ("starts_with_any", "ends_with_any"):
            parts = self._require_list(values[1], line, name)
            checked: list[str] = []
            for part in parts:
                if not isinstance(part, str) or not part:
                    raise AslRuntimeError(
                        f"line {line}: {name} の候補は空でない"
                        "文字列のリストで書いてください"
                    )
                checked.append(part)
            # 🔤 候補のどれかで始まるか・終わるか。候補が空の
            # リストなら false（contains_any と同じ流儀）。
            if name == "starts_with_any":
                return any(text.startswith(part) for part in checked)
            return any(text.endswith(part) for part in checked)
        if name in ("first_unique_char", "last_unique_char"):
            # 🔤 1 回だけ現れる文字の最初・最後のもの。大文字
            # 小文字と空白もそのまま数え、無ければ空の文字列。
            counts: dict[str, int] = {}
            for char in text:
                counts[char] = counts.get(char, 0) + 1
            unique = [char for char in text if counts[char] == 1]
            if not unique:
                return ""
            return unique[0] if name == "first_unique_char" else unique[-1]
        if name == "alternating_case":
            # 🔤 文字だけを小文字・大文字の順に交互にそろえる。
            # 文字でないものはそのまま残し、順番も進めない。
            result: list[str] = []
            upper_next = False
            for char in text:
                if char.isalpha():
                    result.append(
                        char.upper() if upper_next else char.lower()
                    )
                    upper_next = not upper_next
                else:
                    result.append(char)
            return "".join(result)
        if name in ("rot13_text", "caesar_shift"):
            # 🔤 ASCII のアルファベットだけをずらす。大文字小文字
            # は保ち、それ以外はそのまま。ずらす数は 26 で割った
            # 余りで考え、負の数や大きな数も受け付ける。
            shift = 13
            if name == "caesar_shift":
                shift = self._require_integer(
                    values[1], line, name, "ずらす数"
                ) % 26
            result = []
            for char in text:
                if "a" <= char <= "z":
                    result.append(
                        chr((ord(char) - ord("a") + shift) % 26 + ord("a"))
                    )
                elif "A" <= char <= "Z":
                    result.append(
                        chr((ord(char) - ord("A") + shift) % 26 + ord("A"))
                    )
                else:
                    result.append(char)
            return "".join(result)
        if name == "mask_text":
            # 🔤 先頭と末尾の指定した文字数（省略時は 1 文字）を
            # 残し、間を同じ文字数の * で伏せる。残す分で全体が
            # 覆われてしまう短さなら、全部を伏せる。
            keep = 1
            if len(values) == 2:
                keep = self._require_integer(
                    values[1], line, name, "残す文字数"
                )
                if keep < 0:
                    raise AslRuntimeError(
                        f"line {line}: mask_text の残す文字数は "
                        "0 以上で書いてください"
                    )
            if len(text) <= keep * 2:
                return "*" * len(text)
            if keep == 0:
                return "*" * len(text)
            return (
                text[:keep]
                + "*" * (len(text) - keep * 2)
                + text[-keep:]
            )
        if name in ("remove_empty_lines", "sort_lines", "unique_lines"):
            # 🔤 split_lines と同じ分け方の行を整理して、改行で
            # つなぎ直す。空行は空白だけの行も含めて取り除き、
            # 並び替えは文字コード順、重複の除去は最初に現れた
            # 行を残す。行が無ければ空の文字列。
            lines = self._split_lines(text)
            if name == "remove_empty_lines":
                lines = [row for row in lines if row.strip()]
            elif name == "sort_lines":
                lines = sorted(lines)
            else:
                seen: set[str] = set()
                kept: list[str] = []
                for row in lines:
                    if row not in seen:
                        seen.add(row)
                        kept.append(row)
                lines = kept
            return "\n".join(lines)
        if name == "is_pangram":
            # 🔤 ASCII のアルファベット 26 文字が全部現れるか。
            # 大文字小文字は区別しない。
            letters = {
                char.lower()
                for char in text
                if "a" <= char.lower() <= "z" and char.isascii()
            }
            return len(letters) == 26
        if name == "is_isogram":
            # 🔤 文字が 1 つも重なっていないか。大文字小文字は
            # 区別せず、文字でないものは数えない。文字が無ければ
            # 重なりも無いものとして true。
            letters = [
                char.lower() for char in text if char.isalpha()
            ]
            return len(letters) == len(set(letters))
        if name in (
            "find_any",
            "find_last_any",
            "count_any",
            "replace_any",
            "remove_any",
            "split_any",
        ):
            candidates = self._require_candidates(
                values[1], line, name
            )
            # 🔤 候補は重複を取り除き、左から重ならないように
            # 探す。同じ位置では一番長い候補を優先する。
            # 候補が空のリストなら、見つからず・0 回で、
            # 置き換えと取り除きはそのまま、分割は全体が
            # 1 つの要素になる。
            matches = self._find_any_matches(text, candidates)
            if name == "find_any":
                return matches[0][0] if matches else -1
            if name == "find_last_any":
                # 🔤 最後の出現は開始位置が一番後ろのもの。
                # 重なる出現も開始位置の候補にする。
                positions = [
                    index
                    for index in range(len(text))
                    if any(
                        text.startswith(candidate, index)
                        for candidate in candidates
                    )
                ]
                return positions[-1] if positions else -1
            if name == "count_any":
                return len(matches)
            if name == "split_any":
                # 🔤 区切りの前後に空の要素ができてもそのまま
                # 残す（split と同じ流儀）。
                parts: list[str] = []
                start = 0
                for index, candidate in matches:
                    parts.append(text[start:index])
                    start = index + len(candidate)
                parts.append(text[start:])
                return parts
            replacement = ""
            if name == "replace_any":
                replacement = self._require_string(
                    values[2], line, name
                )
            result_parts: list[str] = []
            result_length = 0
            start = 0
            for index, candidate in matches:
                result_parts.append(text[start:index])
                result_parts.append(replacement)
                result_length += index - start + len(replacement)
                start = index + len(candidate)
            result_parts.append(text[start:])
            result_length += len(text) - start
            if result_length > _TEXT_RESULT_LIMIT:
                raise AslRuntimeError(
                    f"line {line}: {name} の結果は "
                    f"{_TEXT_RESULT_LIMIT} 文字までです"
                )
            return "".join(result_parts)
        if name in (
            "trim_chars",
            "trim_left_chars",
            "trim_right_chars",
        ):
            chars = self._require_string(values[1], line, name)
            # 🔤 指定した文字のどれかである間だけ、先頭・末尾
            # から取り除く。空の文字列なら何も取り除かない。
            if not chars:
                return text
            if name == "trim_chars":
                return text.strip(chars)
            if name == "trim_left_chars":
                return text.lstrip(chars)
            return text.rstrip(chars)
        if name in (
            "hiragana_to_katakana",
            "katakana_to_hiragana",
        ):
            # 🔤 ひらがなとカタカナの対応する文字だけを変換
            # し、長音符・漢字・英字などはそのまま残す。
            result = []
            for char in text:
                code = ord(char)
                if name == "hiragana_to_katakana" and (
                    0x3041 <= code <= 0x3096
                    or 0x309D <= code <= 0x309F
                ):
                    result.append(chr(code + 0x60))
                elif name == "katakana_to_hiragana" and (
                    0x30A1 <= code <= 0x30FA
                    or 0x30FD <= code <= 0x30FF
                ):
                    result.append(chr(code - 0x60))
                else:
                    result.append(char)
            return "".join(result)
        if name in ("is_hiragana", "is_katakana"):
            # 🔤 全ての文字がひらがな・カタカナだけか。長音符
            # と中黒はどちらの文字でもないものとして扱い、
            # 空の文字列は false（is_digits などと同じ流儀）。
            if not text:
                return False
            if name == "is_hiragana":
                return all(
                    0x3041 <= ord(char) <= 0x3096
                    or 0x309D <= ord(char) <= 0x309F
                    for char in text
                )
            return all(
                0x30A1 <= ord(char) <= 0x30FA
                or 0x30FD <= ord(char) <= 0x30FF
                for char in text
            )
        if name in (
            "take_words",
            "drop_words",
            "take_lines",
            "drop_lines",
        ):
            # 🔤 split_words / split_lines と同じ分け方で先頭
            # から取り出す・取り除く。単語は半角空白、行は
            # 改行でつなぎ直す。個数は 0 以上で、ある分より
            # 多く指定したらある分だけを返す（take / drop と
            # 同じ流儀）。
            label = (
                "単語数"
                if name in ("take_words", "drop_words")
                else "行数"
            )
            count = self._require_integer(
                values[1], line, name, label
            )
            if count < 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の{label}は "
                    "0 以上で書いてください"
                )
            if name in ("take_words", "drop_words"):
                words = text.split()
                if name == "take_words":
                    return " ".join(words[:count])
                return " ".join(words[count:])
            lines = self._split_lines(text)
            if name == "take_lines":
                return "\n".join(lines[:count])
            return "\n".join(lines[count:])
        if name == "reverse_lines":
            # 🔤 split_lines と同じ分け方の行を逆順にして、
            # 改行でつなぎ直す。行が無ければ空の文字列。
            return "\n".join(reversed(self._split_lines(text)))
        if name == "sort_chars":
            # 🔤 文字を文字コード順に並び替える。空の文字列は
            # そのまま。
            return "".join(sorted(text))
        if name in ("unique_words", "unique_chars"):
            # 🔤 重複を取り除き、最初に現れた順のまま返す。
            # 単語はリスト、文字は文字列。単語の分け方は
            # split_words と同じで、大文字小文字は区別する。
            if name == "unique_words":
                seen_words: set[str] = set()
                kept_words: list[str] = []
                for word in text.split():
                    if word not in seen_words:
                        seen_words.add(word)
                        kept_words.append(word)
                return kept_words
            seen_chars: set[str] = set()
            kept_chars: list[str] = []
            for char in text:
                if char not in seen_chars:
                    seen_chars.add(char)
                    kept_chars.append(char)
            return "".join(kept_chars)
        if name in ("longest_line", "shortest_line"):
            # 🔤 split_lines と同じ分け方の最長・最短の行。
            # 同点は先に現れた行、行が無ければ空の文字列
            # （longest_word / shortest_word と同じ流儀）。
            lines = self._split_lines(text)
            if not lines:
                return ""
            if name == "longest_line":
                return max(lines, key=len)
            return min(lines, key=len)
        if name == "line_lengths":
            # 🔤 split_lines と同じ分け方の各行の文字数。
            # 行が無ければ空のリスト。
            return [
                len(row) for row in self._split_lines(text)
            ]
        if name == "word_lengths":
            # 🔤 split_words と同じ分け方の各単語の文字数。
            # 単語が無ければ空のリスト。
            return [len(word) for word in text.split()]
        if name == "count_unique_words":
            # 🔤 split_words と同じ分け方の単語の種類数。
            # 大文字小文字は区別し、単語が無ければ 0。
            return len(set(text.split()))
        if name in ("center_chars", "center_words"):
            # 🔤 center_elements と同じ流儀で、奇数個なら
            # 真ん中の 1 つ、偶数個なら真ん中の 2 つを返す。
            # 文字は文字列、単語はリスト。空なら取り出せない。
            if name == "center_chars":
                if not text:
                    raise AslRuntimeError(
                        f"line {line}: 空の文字列のcenter_charsは"
                        "取り出せません"
                    )
                middle = len(text) // 2
                if len(text) % 2:
                    return text[middle : middle + 1]
                return text[middle - 1 : middle + 1]
            words = text.split()
            if not words:
                raise AslRuntimeError(
                    f"line {line}: 単語の無い文字列のcenter_wordsは"
                    "取り出せません"
                )
            middle = len(words) // 2
            if len(words) % 2:
                return words[middle : middle + 1]
            return words[middle - 1 : middle + 1]
        if name in ("every_nth_word", "every_nth_char"):
            # 🔤 every_nth と同じ流儀で、先頭から間隔ごとに
            # 取り出す。間隔は 1 以上。単語は半角空白でつなぐ。
            step = self._require_integer(
                values[1], line, name, "間隔"
            )
            if step < 1:
                raise AslRuntimeError(
                    f"line {line}: {name} の間隔は "
                    "1 以上で書いてください"
                )
            if name == "every_nth_word":
                return " ".join(text.split()[::step])
            return text[::step]
        if name in (
            "words_at_least_length",
            "words_at_most_length",
        ):
            # 🔤 split_words と同じ分け方の単語から、長さが
            # 指定以上・以下のものだけを元の順のリストで返す。
            # 長さは 0 以上で、同じ長さの単語も含める。
            length = self._require_integer(
                values[1], line, name, "長さ"
            )
            if length < 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の長さは "
                    "0 以上で書いてください"
                )
            if name == "words_at_least_length":
                return [
                    word
                    for word in text.split()
                    if len(word) >= length
                ]
            return [
                word
                for word in text.split()
                if len(word) <= length
            ]
        if name == "reverse_range_chars":
            # 🔤 reverse_range と同じ流儀で、開始位置から
            # 終了位置の手前までの文字だけを逆順にする。
            # 位置は 0 始まりで、空の範囲は写しになる。
            start = self._require_integer(
                values[1], line, name, "開始位置"
            )
            end = self._require_integer(
                values[2], line, name, "終了位置"
            )
            if start < 0:
                raise AslRuntimeError(
                    f"line {line}: reverse_range_chars の"
                    "開始位置は 0 以上で書いてください"
                )
            if start > end:
                raise AslRuntimeError(
                    f"line {line}: reverse_range_chars の"
                    "開始位置は終了位置以下で書いてください"
                )
            if end > len(text):
                raise AslRuntimeError(
                    f"line {line}: reverse_range_chars の"
                    f"終了位置 {end} は範囲外です"
                    f"（文字は {len(text)} 個です）"
                )
            return (
                text[:start]
                + text[start:end][::-1]
                + text[end:]
            )
        if name == "reverse_each_word":
            # 🔤 split_words と同じ分け方の単語ごとに文字を
            # 逆順にして、半角空白でつなぐ。単語の並びは
            # 変えず、単語が無ければ空の文字列。
            return " ".join(
                word[::-1] for word in text.split()
            )
        if name == "sort_words_by_length":
            # 🔤 sort_words と同じくリストで返し、長さの
            # 短い順に並び替える。同じ長さは元の順のまま。
            return sorted(text.split(), key=len)
        if name == "wrap_words":
            # 🔤 wrap_values の単語版で、各単語の前後に
            # 文字列を付けて半角空白でつなぐ。付ける文字列は
            # 空でもよく、単語が無ければ空の文字列。
            prefix = self._require_string(values[1], line, name)
            suffix = self._require_string(values[2], line, name)
            words = text.split()
            result_length = sum(
                len(prefix) + len(word) + len(suffix)
                for word in words
            ) + max(len(words) - 1, 0)
            if result_length > _TEXT_RESULT_LIMIT:
                raise AslRuntimeError(
                    f"line {line}: wrap_words の結果は "
                    f"{_TEXT_RESULT_LIMIT} 文字までです"
                )
            return " ".join(
                prefix + word + suffix for word in words
            )
        if name in ("count_vowels", "count_consonants"):
            # 🔤 英字の母音（a e i o u、大文字も同じ）と
            # 子音（母音以外の英字）の件数。y は子音として
            # 数え、英字以外は数えない。
            vowels = set("aeiouAEIOU")
            if name == "count_vowels":
                return sum(
                    1 for char in text if char in vowels
                )
            return sum(
                1
                for char in text
                if char.isascii()
                and char.isalpha()
                and char not in vowels
            )
        if name == "is_all_same_char":
            # 🔤 全ての文字が同じか。1 文字は true、空の
            # 文字列は false（is_digits などと同じ流儀）。
            return bool(text) and len(set(text)) == 1
        if name in ("first_half_chars", "second_half_chars"):
            # 🔤 first_half と同じ流儀で、奇数個では真ん中の
            # 文字を前半に入れる。空の文字列はどちらも空。
            middle = (len(text) + 1) // 2
            if name == "first_half_chars":
                return text[:middle]
            return text[middle:]
        if name in ("even_index_chars", "odd_index_chars"):
            # 🔤 位置は 0 始まり。偶数位置は先頭の文字から、
            # 奇数位置は 2 番目の文字から 1 つおきに取る。
            start = 0 if name == "even_index_chars" else 1
            return text[start::2]
        if name in ("even_index_words", "odd_index_words"):
            # 🔤 split_words と同じ分け方の単語を、位置が
            # 偶数・奇数のものだけ元の順のリストで返す。
            start = 0 if name == "even_index_words" else 1
            return text.split()[start::2]
        if name in (
            "remove_shortest_word",
            "remove_longest_word",
        ):
            # 🔤 最も短い・長い単語を 1 個だけ取り除き、
            # 残りを半角空白でつなぐ。同じ長さが複数ある
            # 場合は最初に現れたものを取る。
            words = text.split()
            if not words:
                raise AslRuntimeError(
                    f"line {line}: 単語の無い文字列には {name} "
                    "できる単語がありません"
                )
            if name == "remove_shortest_word":
                index = min(
                    range(len(words)),
                    key=lambda i: len(words[i]),
                )
            else:
                index = max(
                    range(len(words)),
                    key=lambda i: len(words[i]),
                )
            return " ".join(
                words[:index] + words[index + 1 :]
            )
        if name in ("sort_range_chars", "rotate_range_chars"):
            # 🔤 終了位置の文字は範囲に含めない
            # （reverse_range_chars と同じ流儀）。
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
            if end > len(text):
                raise AslRuntimeError(
                    f"line {line}: {name} の終了位置 {end} は"
                    f"範囲外です（文字は {len(text)} 個です）"
                )
            segment = text[start:end]
            if name == "sort_range_chars":
                # 🔤 範囲の中だけを文字コード順に並び替える
                # （sort_chars と同じ順）。
                segment = "".join(sorted(segment))
            else:
                # 🔤 正の数だけ左へ、負の数だけ右へ回す。
                # 範囲の長さで割った余りだけずらす。
                shift = self._require_integer(
                    values[3], line, name, "ずらす数"
                )
                if segment:
                    shift %= len(segment)
                    segment = segment[shift:] + segment[:shift]
            return text[:start] + segment + text[end:]
        if name in (
            "words_between_lengths",
            "count_words_between",
        ):
            # 🔤 長さが下限から上限まで（両端を含む）の単語と
            # その件数。下限・上限は 0 以上で、下限は上限
            # 以下。並びは元の順のまま。
            low = self._require_integer(
                values[1], line, name, "下限"
            )
            high = self._require_integer(
                values[2], line, name, "上限"
            )
            if low < 0 or high < 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の下限と上限は "
                    "0 以上で書いてください"
                )
            if low > high:
                raise AslRuntimeError(
                    f"line {line}: {name} の下限は"
                    "上限以下で書いてください"
                )
            words = [
                word
                for word in text.split()
                if low <= len(word) <= high
            ]
            if name == "words_between_lengths":
                return words
            return len(words)
        if name in (
            "first_third_chars",
            "middle_third_chars",
            "last_third_chars",
        ):
            # 🔤 大きさの差は 1 文字までで、余りは先の部分
            # から順に 1 文字ずつ多くする（first_third と
            # 同じ流儀）。2 文字以下では後の部分が空になる。
            base, extra = divmod(len(text), 3)
            sizes = [
                base + (1 if index < extra else 0)
                for index in range(3)
            ]
            starts = [0, sizes[0], sizes[0] + sizes[1]]
            index = (
                "first_third_chars",
                "middle_third_chars",
                "last_third_chars",
            ).index(name)
            return text[starts[index] : starts[index] + sizes[index]]
        if name in (
            "drop_shortest_words",
            "drop_longest_words",
            "keep_shortest_words",
            "keep_longest_words",
        ):
            # 🔤 単語の分け方は split_words と同じ。同じ長さ
            # が複数ある場合は最初に現れたものから取り除き・
            # 保持する。取り除いた残りは元の順、保持した
            # ものは短い順・長い順に半角空白でつなぐ。
            words = text.split()
            count = self._require_integer(
                values[1], line, name, "個数"
            )
            if count < 0 or count > len(words):
                raise AslRuntimeError(
                    f"line {line}: {name} の個数は 0 から"
                    f"単語の個数（{len(words)} 個）までで"
                    "書いてください"
                )
            shortest = name in (
                "drop_shortest_words",
                "keep_shortest_words",
            )
            order = sorted(
                range(len(words)),
                key=lambda i: (
                    len(words[i]) if shortest else -len(words[i]),
                    i,
                ),
            )
            if name.startswith("keep_"):
                return " ".join(words[i] for i in order[:count])
            removed = set(order[:count])
            return " ".join(
                word
                for index, word in enumerate(words)
                if index not in removed
            )
        if name == "adjacent_word_length_differences":
            # 🔤 隣り合う単語の長さの差の絶対値のリスト。
            # 単語が 1 個以下なら空のリスト。
            lengths = [len(word) for word in text.split()]
            return [
                abs(lengths[index + 1] - lengths[index])
                for index in range(len(lengths) - 1)
            ]
        if name == "reverse_sort_range_chars":
            # 🔤 終了位置の文字は範囲に含めない
            # （sort_range_chars と同じ流儀）。範囲の中だけ
            # 文字コードの降順に並び替え、空の範囲は写し。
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
            if end > len(text):
                raise AslRuntimeError(
                    f"line {line}: {name} の終了位置 {end} は"
                    f"範囲外です（文字は {len(text)} 個です）"
                )
            segment = "".join(sorted(text[start:end], reverse=True))
            return text[:start] + segment + text[end:]
        if name in (
            "count_words_longer_than",
            "count_words_shorter_than",
        ):
            # 🔤 境界より厳密に長い・短い単語の件数。
            # 境界は 0 以上。
            bound = self._require_integer(
                values[1], line, name, "境界"
            )
            if bound < 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の境界は "
                    "0 以上で書いてください"
                )
            if name == "count_words_longer_than":
                return sum(
                    1 for word in text.split() if len(word) > bound
                )
            return sum(
                1 for word in text.split() if len(word) < bound
            )
        if name in ("chars_between", "count_chars_between"):
            # 🔤 下限から上限まで（両端を含む）の文字コード
            # 範囲に入る文字を元の順でつないだ文字列と、
            # その件数。下限・上限は 1 文字で、下限は上限
            # 以下。大文字小文字は区別する。
            low = self._require_string(values[1], line, name)
            high = self._require_string(values[2], line, name)
            if len(low) != 1 or len(high) != 1:
                raise AslRuntimeError(
                    f"line {line}: {name} の下限と上限は "
                    "1 文字で書いてください"
                )
            if low > high:
                raise AslRuntimeError(
                    f"line {line}: {name} の下限は"
                    "上限以下で書いてください"
                )
            kept = "".join(
                char for char in text if low <= char <= high
            )
            if name == "chars_between":
                return kept
            return len(kept)
        if name in (
            "first_quarter_chars",
            "second_quarter_chars",
            "third_quarter_chars",
            "fourth_quarter_chars",
        ):
            # 🔤 大きさの差は 1 文字までで、余りは先の部分
            # から順に 1 文字ずつ多くする（3 等分と同じ
            # 流儀）。3 文字以下では後の部分が空になる。
            base, extra = divmod(len(text), 4)
            sizes = [
                base + (1 if index < extra else 0)
                for index in range(4)
            ]
            starts = [0]
            for size in sizes[:-1]:
                starts.append(starts[-1] + size)
            index = (
                "first_quarter_chars",
                "second_quarter_chars",
                "third_quarter_chars",
                "fourth_quarter_chars",
            ).index(name)
            return text[starts[index] : starts[index] + sizes[index]]
        if name in (
            "count_words_at_least_length",
            "count_words_at_most_length",
            "words_longer_than",
            "words_shorter_than",
        ):
            # 🔤 長さの境界で単語を数え・絞る。以上・以下は
            # 境界そのものも数え、より長い・短いは含めない。
            # 境界は 0 以上で、単語の分け方は split_words と
            # 同じ。絞った単語は元の順のリストで返す。
            bound = self._require_integer(
                values[1], line, name, "境界"
            )
            if bound < 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の境界は "
                    "0 以上で書いてください"
                )
            words = text.split()
            if name == "count_words_at_least_length":
                return sum(
                    1 for word in words if len(word) >= bound
                )
            if name == "count_words_at_most_length":
                return sum(
                    1 for word in words if len(word) <= bound
                )
            if name == "words_longer_than":
                return [
                    word for word in words if len(word) > bound
                ]
            return [word for word in words if len(word) < bound]
        if name in (
            "adjacent_word_length_maxima",
            "adjacent_word_length_minima",
            "adjacent_word_length_averages",
        ):
            # 🔤 隣り合う単語の長さの大きい方・小さい方と
            # 平均。単語が 1 個以下なら空のリスト。平均の
            # 合計は math.fsum 経由で求める。
            lengths = [len(word) for word in text.split()]
            pairs = list(zip(lengths, lengths[1:], strict=False))
            if name == "adjacent_word_length_maxima":
                return [max(before, after) for before, after in pairs]
            if name == "adjacent_word_length_minima":
                return [min(before, after) for before, after in pairs]
            return [
                self._sum_statistic([before, after]) / 2
                for before, after in pairs
            ]
        if name in ("chars_above", "chars_below"):
            # 🔤 境界より上・下の文字コードの文字を元の順で
            # つないだ文字列。境界は 1 文字で、境界そのもの
            # は含めない。大文字小文字は区別する。
            bound = self._require_string(values[1], line, name)
            if len(bound) != 1:
                raise AslRuntimeError(
                    f"line {line}: {name} の境界は "
                    "1 文字で書いてください"
                )
            if name == "chars_above":
                return "".join(
                    char for char in text if char > bound
                )
            return "".join(char for char in text if char < bound)
        if name in (
            "first_fifth_chars",
            "second_fifth_chars",
            "third_fifth_chars",
            "fourth_fifth_chars",
            "fifth_fifth_chars",
        ):
            # 🔤 大きさの差は 1 文字までで、余りは先の部分
            # から順に 1 文字ずつ多くする（4 等分と同じ
            # 流儀）。4 文字以下では後の部分が空になる。
            base, extra = divmod(len(text), 5)
            sizes = [
                base + (1 if index < extra else 0)
                for index in range(5)
            ]
            starts = [0]
            for size in sizes[:-1]:
                starts.append(starts[-1] + size)
            index = (
                "first_fifth_chars",
                "second_fifth_chars",
                "third_fifth_chars",
                "fourth_fifth_chars",
                "fifth_fifth_chars",
            ).index(name)
            return text[starts[index] : starts[index] + sizes[index]]
        if name in (
            "count_lines_at_least_length",
            "count_lines_at_most_length",
            "lines_longer_than",
            "lines_shorter_than",
        ):
            # 🔤 長さの境界で行を数え・絞る。以上・以下は
            # 境界そのものも数え、より長い・短いは含めない。
            # 境界は 0 以上で、行の分け方は split_lines と
            # 同じ。絞った行は元の順のリストで返す。
            bound = self._require_integer(
                values[1], line, name, "境界"
            )
            if bound < 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の境界は "
                    "0 以上で書いてください"
                )
            lines = self._split_lines(text)
            if name == "count_lines_at_least_length":
                return sum(
                    1 for row in lines if len(row) >= bound
                )
            if name == "count_lines_at_most_length":
                return sum(
                    1 for row in lines if len(row) <= bound
                )
            if name == "lines_longer_than":
                return [
                    row for row in lines if len(row) > bound
                ]
            return [row for row in lines if len(row) < bound]
        if name in (
            "adjacent_line_length_maxima",
            "adjacent_line_length_minima",
            "adjacent_line_length_averages",
        ):
            # 🔤 隣り合う行の長さの大きい方・小さい方と
            # 平均。行が 1 行以下なら空のリスト。平均の
            # 合計は math.fsum 経由で求める。
            lengths = [
                len(row) for row in self._split_lines(text)
            ]
            pairs = list(zip(lengths, lengths[1:], strict=False))
            if name == "adjacent_line_length_maxima":
                return [max(before, after) for before, after in pairs]
            if name == "adjacent_line_length_minima":
                return [min(before, after) for before, after in pairs]
            return [
                self._sum_statistic([before, after]) / 2
                for before, after in pairs
            ]
        if name in ("chars_at_or_above", "chars_at_or_below"):
            # 🔤 境界そのものを含む上・下の文字コードの
            # 文字を元の順でつないだ文字列。境界は 1 文字。
            # 大文字小文字は区別する。
            bound = self._require_string(values[1], line, name)
            if len(bound) != 1:
                raise AslRuntimeError(
                    f"line {line}: {name} の境界は "
                    "1 文字で書いてください"
                )
            if name == "chars_at_or_above":
                return "".join(
                    char for char in text if char >= bound
                )
            return "".join(char for char in text if char <= bound)
        if name in (
            "first_sixth_chars",
            "second_sixth_chars",
            "third_sixth_chars",
            "fourth_sixth_chars",
            "fifth_sixth_chars",
            "sixth_sixth_chars",
        ):
            # 🔤 大きさの差は 1 文字までで、余りは先の部分
            # から順に 1 文字ずつ多くする（5 等分と同じ
            # 流儀）。5 文字以下では後の部分が空になる。
            base, extra = divmod(len(text), 6)
            sizes = [
                base + (1 if index < extra else 0)
                for index in range(6)
            ]
            starts = [0]
            for size in sizes[:-1]:
                starts.append(starts[-1] + size)
            index = (
                "first_sixth_chars",
                "second_sixth_chars",
                "third_sixth_chars",
                "fourth_sixth_chars",
                "fifth_sixth_chars",
                "sixth_sixth_chars",
            ).index(name)
            return text[starts[index] : starts[index] + sizes[index]]
        if name in (
            "words_exactly_length",
            "count_words_exactly_length",
            "lines_exactly_length",
            "count_lines_exactly_length",
        ):
            # 🔤 長さが境界ちょうどの単語・行を元の順で
            # 取り出し、件数も数える。境界は 0 以上で、
            # 単語と行の分け方は split_words / split_lines
            # と同じ。
            bound = self._require_integer(
                values[1], line, name, "境界"
            )
            if bound < 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の境界は "
                    "0 以上で書いてください"
                )
            if name in (
                "words_exactly_length",
                "count_words_exactly_length",
            ):
                items = text.split()
            else:
                items = self._split_lines(text)
            matched = [
                item for item in items if len(item) == bound
            ]
            if name.startswith("count_"):
                return len(matched)
            return matched
        if name in (
            "adjacent_word_length_sums",
            "adjacent_line_length_sums",
            "adjacent_line_length_differences",
        ):
            # 🔤 隣り合う単語・行の長さの和と、行の長さの
            # 差の絶対値。対象が 1 個以下なら空のリスト。
            if name == "adjacent_word_length_sums":
                lengths = [len(word) for word in text.split()]
            else:
                lengths = [
                    len(row) for row in self._split_lines(text)
                ]
            pairs = list(zip(lengths, lengths[1:], strict=False))
            if name == "adjacent_line_length_differences":
                return [
                    abs(before - after)
                    for before, after in pairs
                ]
            return [
                before + after for before, after in pairs
            ]
        if name in (
            "first_seventh_chars",
            "second_seventh_chars",
            "third_seventh_chars",
            "fourth_seventh_chars",
            "fifth_seventh_chars",
            "sixth_seventh_chars",
            "seventh_seventh_chars",
        ):
            # 🔤 大きさの差は 1 文字までで、余りは先の部分
            # から順に 1 文字ずつ多くする（6 等分と同じ
            # 流儀）。6 文字以下では後の部分が空になる。
            base, extra = divmod(len(text), 7)
            sizes = [
                base + (1 if index < extra else 0)
                for index in range(7)
            ]
            starts = [0]
            for size in sizes[:-1]:
                starts.append(starts[-1] + size)
            index = (
                "first_seventh_chars",
                "second_seventh_chars",
                "third_seventh_chars",
                "fourth_seventh_chars",
                "fifth_seventh_chars",
                "sixth_seventh_chars",
                "seventh_seventh_chars",
            ).index(name)
            return text[starts[index] : starts[index] + sizes[index]]
        if name in (
            "words_not_exactly_length",
            "count_words_not_exactly_length",
            "lines_not_exactly_length",
            "count_lines_not_exactly_length",
        ):
            # 🔤 長さが境界ちょうどでない単語・行を元の順で
            # 取り出し、件数も数える。境界は 0 以上で、
            # 単語と行の分け方は split_words / split_lines
            # と同じ。
            bound = self._require_integer(
                values[1], line, name, "境界"
            )
            if bound < 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の境界は "
                    "0 以上で書いてください"
                )
            if name in (
                "words_not_exactly_length",
                "count_words_not_exactly_length",
            ):
                items = text.split()
            else:
                items = self._split_lines(text)
            matched = [
                item for item in items if len(item) != bound
            ]
            if name.startswith("count_"):
                return len(matched)
            return matched
        if name in (
            "adjacent_word_length_products",
            "adjacent_line_length_products",
        ):
            # 🔤 隣り合う単語・行の長さの積。対象が 1 個
            # 以下なら空のリスト。
            if name == "adjacent_word_length_products":
                lengths = [len(word) for word in text.split()]
            else:
                lengths = [
                    len(row) for row in self._split_lines(text)
                ]
            pairs = list(zip(lengths, lengths[1:], strict=False))
            return [
                before * after for before, after in pairs
            ]
        if name == "count_distinct_chars":
            # 🔤 文字の種類数（count_unique_words の文字版）。
            # 大文字小文字は区別し、空の文字列は 0。
            return len(set(text))
        if name == "is_alphanumeric":
            # 🔤 文字（仮名・漢字・アルファベットなど）と十進
            # 数字だけか。空の文字列は false（is_digits /
            # is_letters と同じ流儀）。
            return bool(text) and all(
                unicodedata.category(char).startswith("L")
                or unicodedata.category(char) == "Nd"
                for char in text
            )
        # 🔤 split は区切りで分けてリストにする。空の区切りは弾く。
        separator = self._require_string(values[1], line, name)
        if not separator:
            raise AslRuntimeError(
                f"line {line}: split の区切りは空にできません"
            )
        return text.split(separator)
