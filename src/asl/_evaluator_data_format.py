# 🗂️ データ形式の拡充
# Evaluator のミックスインとして使う。単体では使わない。
# メソッド本文は分割前の evaluator.py からそのまま移した。


import datetime
import json
import math
import re
import tomllib
from urllib.parse import quote_plus, unquote_plus

from ._evaluator_common import _TEXT_RESULT_LIMIT, AslRuntimeError, _is_number


class _DataFormatMixin:
    """🗂️ データ形式の拡充。Evaluator のミックスインとして使う。"""

    # 📌 データ形式の拡充（Phase 52 / 63 / 74 / 85）
    def _data_format_builtin(
        self, name: str, values: list[object], line: int
    ) -> object:
        # 🧾 JSON と CSV の相互変換、クエリ文字列、キーと値の行、
        # Markdown 表を扱う。どれも新しい値の型は作らず、文字列・
        # 辞書・リストで行き来する。重なったキーや列数の違いなど、
        # 黙って捨てると情報が失われる形は日本語エラーにする。
        # Phase 63 では既存形式の検証、INI の読み書き、形式同士の
        # 変換、CSV の整形と並び替え、JSON の深さを足した。
        # 🧾 Phase 74 では TOML の読み書きと検証、INI・キーと値の
        # 行と JSON の変換、整形と並び替え、CSV の列の取り出し、
        # Markdown 表の形を足した。
        # 🧾 Phase 85 では TOML・クエリ文字列・Markdown 表と JSON
        # の変換、TOML と Markdown 表の整形と並び替え、Markdown
        # 表の列の取り出し、CSV の転置と行の逆順を足した。
        # 🧾 Phase 96 では形式同士の変換、キーと値の行と
        # JSON Lines の整形、表の転置と逆順、行数と
        # セクション名の集計を足した。
        # 🧾 Phase 107 では表と JSON Lines、INI と CSV の
        # 変換、順序の逆転、件数の集計を足した。
        # 🧾 Phase 118 ではキーと値・クエリ文字列・INI と
        # CSV / JSON Lines の変換、見出し・キー・セクションの
        # 抽出と集計を足した。
        # 🧾 Phase 129 ではキーと値・クエリ文字列と
        # JSON Lines、TOML と CSV の変換、キー・値の抽出と
        # 件数の集計を足した。
        # 🧾 Phase 140 では INI・TOML・キーと値・クエリ
        # 文字列と Markdown 表、TOML と JSON Lines の変換、
        # キーと件数の抽出と集計を足した。
        # 🧾 Phase 151 ではキーと値・クエリ文字列と平らな
        # TOML の変換、値の抽出、JSON Lines の 3 等分・
        # 範囲の降順・隣り合う長さの差を足した。
        if name in (
            "key_values_to_toml",
            "query_string_to_toml",
            "query_string_values",
            "key_values_values",
        ):
            text = self._require_string(values[0], line, name)
            flat_pairs = (
                self._parse_key_values(text, line)
                if name
                in ("key_values_to_toml", "key_values_values")
                else self._parse_query_string(text, line)
            )
            if name in ("query_string_values", "key_values_values"):
                return list(flat_pairs.values())
            return self._to_toml(dict(flat_pairs), line)
        if name in ("toml_to_key_values", "toml_to_query_string"):
            text = self._require_string(values[0], line, name)
            flat_toml = self._parse_toml(text, line)
            for key, value in flat_toml.items():
                if isinstance(value, (list, dict)):
                    raise AslRuntimeError(
                        f"line {line}: {name} のキー '{key}' の"
                        "値は文字列か数値か真偽値だけです"
                    )
            if name == "toml_to_key_values":
                return self._to_key_values(flat_toml, line)
            return self._to_query_string(flat_toml, line)
        if name == "ini_section_values":
            text = self._require_string(values[0], line, name)
            section = self._require_string(values[1], line, name)
            parsed_ini = self._parse_ini(text, line)
            if section not in parsed_ini:
                raise AslRuntimeError(
                    f"line {line}: ini_section_values の"
                    f"セクション '{section}' はありません"
                )
            return list(parsed_ini[section].values())
        if name == "toml_section_values":
            text = self._require_string(values[0], line, name)
            section = self._require_string(values[1], line, name)
            parsed_toml = self._parse_toml(text, line)
            entries = parsed_toml.get(section)
            if not isinstance(entries, dict):
                raise AslRuntimeError(
                    f"line {line}: toml_section_values の表 "
                    f"'{section}' はありません"
                )
            return list(entries.values())
        if name in (
            "first_third_json_lines",
            "middle_third_json_lines",
            "last_third_json_lines",
            "reverse_sort_range_json_lines",
            "adjacent_json_line_length_differences",
        ):
            text = self._require_string(values[0], line, name)
            items = self._parse_json_lines_text(text, line)
            dumped = [
                self._dump_json(item, line) for item in items
            ]
            if name == "adjacent_json_line_length_differences":
                return [
                    abs(len(right) - len(left))
                    for left, right in zip(
                        dumped, dumped[1:], strict=False
                    )
                ]
            if name == "reverse_sort_range_json_lines":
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
                if end > len(dumped):
                    raise AslRuntimeError(
                        f"line {line}: {name} の終了位置 {end} "
                        f"は範囲外です（件は {len(dumped)} "
                        "件です）"
                    )
                segment = sorted(
                    dumped[start:end], reverse=True
                )
                chosen = (
                    dumped[:start] + segment + dumped[end:]
                )
            else:
                base, extra = divmod(len(dumped), 3)
                sizes = [
                    base + (1 if index < extra else 0)
                    for index in range(3)
                ]
                starts = [0, sizes[0], sizes[0] + sizes[1]]
                index = (
                    "first_third_json_lines",
                    "middle_third_json_lines",
                    "last_third_json_lines",
                ).index(name)
                chosen = dumped[
                    starts[index] : starts[index] + sizes[index]
                ]
            return self._check_data_text_result(
                "".join(f"{row}\n" for row in chosen),
                line,
                name,
            )
        if name in (
            "ini_to_markdown_table",
            "toml_to_markdown_table",
            "toml_to_json_lines",
        ):
            text = self._require_string(values[0], line, name)
            parsed_sections = (
                self._parse_ini(text, line)
                if name == "ini_to_markdown_table"
                else self._parse_toml(text, line)
            )
            section_rows: list[object] = [
                ["section", "key", "value"]
            ]
            section_records: list[dict[str, object]] = []
            for section, entries in parsed_sections.items():
                if not isinstance(entries, dict):
                    raise AslRuntimeError(
                        f"line {line}: {name} の '{section}' は"
                        "表（辞書）で書いてください"
                    )
                if not entries:
                    section_rows.append([section, "", ""])
                    section_records.append(
                        {"section": section, "key": "", "value": ""}
                    )
                for key, value in entries.items():
                    if isinstance(value, (list, dict)):
                        raise AslRuntimeError(
                            f"line {line}: {name} のセクション "
                            f"'{section}' のキー '{key}' の値は"
                            "文字列か数値か真偽値だけです"
                        )
                    section_rows.append([section, key, value])
                    section_records.append(
                        {
                            "section": section,
                            "key": key,
                            "value": value,
                        }
                    )
            if name == "toml_to_json_lines":
                return self._check_data_text_result(
                    "".join(
                        f"{self._dump_json(record, line)}\n"
                        for record in section_records
                    ),
                    line,
                    name,
                )
            return self._to_markdown_table(
                section_rows, line, name=name
            )
        if name in (
            "markdown_table_to_ini",
            "markdown_table_to_toml",
        ):
            text = self._require_string(values[0], line, name)
            table_rows = self._parse_markdown_table(text, line)
            if table_rows[0] != ["section", "key", "value"]:
                raise AslRuntimeError(
                    f"line {line}: {name} の見出しは "
                    "section,key,value で書いてください"
                )
            converted_sections: dict[str, dict[str, str]] = {}
            for section, key, value in table_rows[1:]:
                if not self._is_ini_section(section):
                    raise AslRuntimeError(
                        f"line {line}: {name} のセクション名 "
                        f"'{section}' は使えません"
                    )
                entries = converted_sections.setdefault(section, {})
                if not key:
                    if value:
                        raise AslRuntimeError(
                            f"line {line}: {name} のキーが空の行は"
                            "値も空にしてください"
                        )
                    continue
                if not self._is_data_key(key):
                    raise AslRuntimeError(
                        f"line {line}: {name} のキー '{key}' は"
                        "使えません"
                    )
                if key in entries:
                    raise AslRuntimeError(
                        f"line {line}: {name} のセクション "
                        f"'{section}' のキー '{key}' が"
                        "重なっています"
                    )
                entries[key] = value
            if name == "markdown_table_to_ini":
                return self._to_ini(converted_sections, line)
            return self._to_toml(converted_sections, line)
        if name in (
            "key_values_to_markdown_table",
            "query_string_to_markdown_table",
        ):
            text = self._require_string(values[0], line, name)
            parsed_pair_map = (
                self._parse_key_values(text, line)
                if name == "key_values_to_markdown_table"
                else self._parse_query_string(text, line)
            )
            pair_rows: list[object] = [["key", "value"]]
            pair_rows.extend(
                [key, value]
                for key, value in parsed_pair_map.items()
            )
            return self._to_markdown_table(
                pair_rows, line, name=name
            )
        if name in (
            "markdown_table_to_key_values",
            "markdown_table_to_query_string",
        ):
            text = self._require_string(values[0], line, name)
            table_rows = self._parse_markdown_table(text, line)
            if table_rows[0] != ["key", "value"]:
                raise AslRuntimeError(
                    f"line {line}: {name} の見出しは "
                    "key,value で書いてください"
                )
            converted_pair_map: dict[str, str] = {}
            for key, value in table_rows[1:]:
                if name == "markdown_table_to_key_values":
                    if not self._is_data_key(key):
                        raise AslRuntimeError(
                            f"line {line}: {name} のキー "
                            f"'{key}' は使えません"
                        )
                elif not key or any(
                    ord(char) < 32 or ord(char) == 127
                    for char in key
                ):
                    raise AslRuntimeError(
                        f"line {line}: {name} のキーは空や"
                        "書けない文字にできません"
                    )
                if key in converted_pair_map:
                    raise AslRuntimeError(
                        f"line {line}: {name} のキー '{key}' が"
                        "重なっています"
                    )
                converted_pair_map[key] = value
            if name == "markdown_table_to_key_values":
                return self._to_key_values(
                    converted_pair_map, line
                )
            return self._to_query_string(converted_pair_map, line)
        if name == "json_lines_to_toml":
            text = self._require_string(values[0], line, name)
            converted_toml_map: dict[str, dict[str, object]] = {}
            for index, item in enumerate(
                self._parse_json_lines_text(text, line), start=1
            ):
                if not isinstance(item, dict) or set(item) != {
                    "section",
                    "key",
                    "value",
                }:
                    raise AslRuntimeError(
                        f"line {line}: json_lines_to_toml の "
                        f"{index} 件目は section・key・value の"
                        "辞書で書いてください"
                    )
                section = item["section"]
                key = item["key"]
                value = item["value"]
                if not isinstance(section, str) or not isinstance(
                    key, str
                ):
                    raise AslRuntimeError(
                        f"line {line}: json_lines_to_toml の "
                        f"{index} 件目の section・key は文字列で"
                        "書いてください"
                    )
                if not section or any(
                    ord(char) < 32 or ord(char) == 127
                    for char in section + key
                ):
                    raise AslRuntimeError(
                        f"line {line}: json_lines_to_toml の "
                        f"{index} 件目の section・key は空や"
                        "書けない文字にできません"
                    )
                entries = converted_toml_map.setdefault(section, {})
                if not key:
                    if value != "":
                        raise AslRuntimeError(
                            f"line {line}: json_lines_to_toml の"
                            "キーが空の件は値も空の文字列に"
                            "してください"
                        )
                    continue
                if isinstance(value, (list, dict)) or value is None:
                    raise AslRuntimeError(
                        f"line {line}: json_lines_to_toml の"
                        f"セクション '{section}' のキー "
                        f"'{key}' の値は文字列か数値か真偽値"
                        "だけです"
                    )
                if key in entries:
                    raise AslRuntimeError(
                        f"line {line}: json_lines_to_toml の"
                        f"セクション '{section}' のキー "
                        f"'{key}' が重なっています"
                    )
                entries[key] = value
            return self._to_toml(converted_toml_map, line)
        if name == "ini_section_keys":
            text = self._require_string(values[0], line, name)
            section = self._require_string(values[1], line, name)
            parsed_ini_map = self._parse_ini(text, line)
            if section not in parsed_ini_map:
                raise AslRuntimeError(
                    f"line {line}: ini_section_keys の"
                    f"セクション '{section}' はありません"
                )
            return list(parsed_ini_map[section].keys())
        if name in ("toml_key_counts", "count_toml_entries"):
            text = self._require_string(values[0], line, name)
            parsed_toml_map = self._parse_toml(text, line)
            key_counts = {
                section: len(entries)
                for section, entries in parsed_toml_map.items()
                if isinstance(entries, dict)
            }
            if name == "toml_key_counts":
                return key_counts
            return sum(key_counts.values())
        if name in (
            "key_values_to_json_lines",
            "query_string_to_json_lines",
            "query_string_keys",
            "key_values_keys",
            "count_query_string_pairs",
            "count_key_values",
        ):
            text = self._require_string(values[0], line, name)
            parsed_pairs = (
                self._parse_key_values(text, line)
                if name
                in (
                    "key_values_to_json_lines",
                    "key_values_keys",
                    "count_key_values",
                )
                else self._parse_query_string(text, line)
            )
            if name in ("query_string_keys", "key_values_keys"):
                return list(parsed_pairs.keys())
            if name in (
                "count_query_string_pairs",
                "count_key_values",
            ):
                return len(parsed_pairs)
            return self._check_data_text_result(
                "".join(
                    f"{self._dump_json(record, line)}\n"
                    for record in (
                        {"key": key, "value": value}
                        for key, value in parsed_pairs.items()
                    )
                ),
                line,
                name,
            )
        if name in (
            "json_lines_to_key_values",
            "json_lines_to_query_string",
        ):
            text = self._require_string(values[0], line, name)
            converted_pairs: dict[str, str] = {}
            for index, item in enumerate(
                self._parse_json_lines_text(text, line), start=1
            ):
                if not isinstance(item, dict) or set(item) != {
                    "key",
                    "value",
                }:
                    raise AslRuntimeError(
                        f"line {line}: {name} の {index} 件目は"
                        "key・value の辞書で書いてください"
                    )
                key = item["key"]
                value = item["value"]
                if not isinstance(key, str) or not isinstance(
                    value, str
                ):
                    raise AslRuntimeError(
                        f"line {line}: {name} の {index} 件目の"
                        "key・value は文字列で書いてください"
                    )
                if name == "json_lines_to_key_values":
                    if not self._is_data_key(key):
                        raise AslRuntimeError(
                            f"line {line}: {name} のキー "
                            f"'{key}' は使えません"
                        )
                    if value != value.strip():
                        raise AslRuntimeError(
                            f"line {line}: {name} のキー "
                            f"'{key}' の値の前後に空白は"
                            "入れられません"
                        )
                elif not key or any(
                    ord(char) < 32 or ord(char) == 127
                    for char in key
                ):
                    raise AslRuntimeError(
                        f"line {line}: {name} のキーは"
                        "空や書けない文字にできません"
                    )
                if key in converted_pairs:
                    raise AslRuntimeError(
                        f"line {line}: {name} のキー '{key}' が"
                        "重なっています"
                    )
                converted_pairs[key] = value
            if name == "json_lines_to_key_values":
                return self._to_key_values(converted_pairs, line)
            return self._to_query_string(converted_pairs, line)
        if name in ("toml_to_csv", "csv_to_toml"):
            delimiter = self._csv_delimiter(name, values, line)
            text = self._require_string(values[0], line, name)
            if name == "toml_to_csv":
                parsed_toml = self._parse_toml(text, line)
                fields = [["section", "key", "value"]]
                for section, entries in parsed_toml.items():
                    if not isinstance(entries, dict):
                        raise AslRuntimeError(
                            f"line {line}: toml_to_csv の "
                            f"'{section}' は表（辞書）で"
                            "書いてください"
                        )
                    if not entries:
                        fields.append([section, "", ""])
                    for key, value in entries.items():
                        if isinstance(value, (list, dict)):
                            raise AslRuntimeError(
                                f"line {line}: toml_to_csv の"
                                f"セクション '{section}' のキー "
                                f"'{key}' の値は文字列か数値か"
                                "真偽値だけです"
                            )
                        fields.append(
                            [
                                section,
                                key,
                                self._csv_field(
                                    value,
                                    line,
                                    name,
                                    len(fields) + 1,
                                    3,
                                ),
                            ]
                        )
                return self._check_data_text_result(
                    self._csv_text(fields, delimiter), line, name
                )
            rows = [
                row
                for row, _ in self._parse_csv_rows(
                    text, line, delimiter
                )
            ]
            if not rows or rows[0] != ["section", "key", "value"]:
                raise AslRuntimeError(
                    f"line {line}: csv_to_toml の見出しは"
                    "section,key,value で書いてください"
                )
            converted_toml: dict[str, dict[str, str]] = {}
            for section, key, value in rows[1:]:
                if not self._is_ini_section(section):
                    raise AslRuntimeError(
                        f"line {line}: csv_to_toml の"
                        f"セクション名 '{section}' は使えません"
                    )
                entries = converted_toml.setdefault(section, {})
                if not key:
                    if value:
                        raise AslRuntimeError(
                            f"line {line}: csv_to_toml のキーが"
                            "空の行は値も空にしてください"
                        )
                    continue
                if not self._is_data_key(key):
                    raise AslRuntimeError(
                        f"line {line}: csv_to_toml のキー "
                        f"'{key}' は使えません"
                    )
                if key in entries:
                    raise AslRuntimeError(
                        f"line {line}: csv_to_toml のセクション "
                        f"'{section}' のキー '{key}' が"
                        "重なっています"
                    )
                entries[key] = value
            return self._to_toml(converted_toml, line)
        if name == "toml_section_keys":
            text = self._require_string(values[0], line, name)
            section = self._require_string(values[1], line, name)
            parsed_toml = self._parse_toml(text, line)
            entries = parsed_toml.get(section)
            if not isinstance(entries, dict):
                raise AslRuntimeError(
                    f"line {line}: toml_section_keys の表 "
                    f"'{section}' はありません"
                )
            return list(entries.keys())
        if name == "json_lines_values":
            text = self._require_string(values[0], line, name)
            key = self._require_string(values[1], line, name)
            if not key:
                raise AslRuntimeError(
                    f"line {line}: json_lines_values のキーは"
                    "空にできません"
                )
            extracted: list[object] = []
            for index, item in enumerate(
                self._parse_json_lines_text(text, line), start=1
            ):
                if not isinstance(item, dict):
                    raise AslRuntimeError(
                        f"line {line}: json_lines_values の "
                        f"{index} 件目は辞書で書いてください"
                    )
                if key not in item:
                    raise AslRuntimeError(
                        f"line {line}: json_lines_values の "
                        f"{index} 件目にキー '{key}' はありません"
                    )
                extracted.append(item[key])
            return extracted
        if name == "count_toml_sections":
            text = self._require_string(values[0], line, name)
            return sum(
                1
                for value in self._parse_toml(text, line).values()
                if isinstance(value, dict)
            )
        if name in (
            "key_values_to_csv",
            "csv_to_key_values",
            "query_string_to_csv",
            "csv_to_query_string",
            "count_csv_columns",
        ):
            delimiter = self._csv_delimiter(name, values, line)
            text = self._require_string(values[0], line, name)
            if name == "count_csv_columns":
                rows = self._parse_csv_rows(text, line, delimiter)
                return len(rows[0][0]) if rows else 0
            if name in ("key_values_to_csv", "query_string_to_csv"):
                parsed = (
                    self._parse_key_values(text, line)
                    if name == "key_values_to_csv"
                    else self._parse_query_string(text, line)
                )
                fields = [["key", "value"]]
                fields.extend(
                    [key, value] for key, value in parsed.items()
                )
                return self._check_data_text_result(
                    self._csv_text(fields, delimiter), line, name
                )
            rows = [
                row
                for row, _ in self._parse_csv_rows(
                    text, line, delimiter
                )
            ]
            if not rows or rows[0] != ["key", "value"]:
                raise AslRuntimeError(
                    f"line {line}: {name} の見出しは"
                    "key,value で書いてください"
                )
            converted_kv: dict[str, str] = {}
            for key, value in rows[1:]:
                if name == "csv_to_key_values":
                    if not self._is_data_key(key):
                        raise AslRuntimeError(
                            f"line {line}: csv_to_key_values の"
                            f"キー '{key}' は使えません"
                        )
                    if value != value.strip():
                        raise AslRuntimeError(
                            f"line {line}: csv_to_key_values の"
                            f"キー '{key}' の値の前後に空白は"
                            "入れられません"
                        )
                elif not key or any(
                    ord(char) < 32 or ord(char) == 127
                    for char in key
                ):
                    raise AslRuntimeError(
                        f"line {line}: csv_to_query_string の"
                        "キーは空や書けない文字にできません"
                    )
                if key in converted_kv:
                    raise AslRuntimeError(
                        f"line {line}: {name} のキー '{key}' が"
                        "重なっています"
                    )
                converted_kv[key] = value
            if name == "csv_to_key_values":
                return self._to_key_values(converted_kv, line)
            return self._to_query_string(converted_kv, line)
        if name == "ini_to_json_lines":
            text = self._require_string(values[0], line, name)
            records = []
            for section, entries in self._parse_ini(
                text, line
            ).items():
                if not entries:
                    records.append(
                        {"section": section, "key": "", "value": ""}
                    )
                for key, value in entries.items():
                    records.append(
                        {
                            "section": section,
                            "key": key,
                            "value": value,
                        }
                    )
            return self._check_data_text_result(
                "".join(
                    f"{self._dump_json(record, line)}\n"
                    for record in records
                ),
                line,
                name,
            )
        if name == "json_lines_to_ini":
            text = self._require_string(values[0], line, name)
            items = self._parse_json_lines_text(text, line)
            converted_ini: dict[str, dict[str, str]] = {}
            for index, item in enumerate(items, start=1):
                if not isinstance(item, dict) or set(item) != {
                    "section",
                    "key",
                    "value",
                }:
                    raise AslRuntimeError(
                        f"line {line}: json_lines_to_ini の "
                        f"{index} 件目は section・key・value の"
                        "辞書で書いてください"
                    )
                section = item["section"]
                key = item["key"]
                value = item["value"]
                if not all(
                    isinstance(part, str)
                    for part in (section, key, value)
                ):
                    raise AslRuntimeError(
                        f"line {line}: json_lines_to_ini の "
                        f"{index} 件目の section・key・value は"
                        "文字列で書いてください"
                    )
                assert isinstance(section, str)
                assert isinstance(key, str)
                assert isinstance(value, str)
                if not self._is_ini_section(section):
                    raise AslRuntimeError(
                        f"line {line}: json_lines_to_ini の"
                        f"セクション名 '{section}' は使えません"
                    )
                entries = converted_ini.setdefault(section, {})
                if not key:
                    if value:
                        raise AslRuntimeError(
                            f"line {line}: json_lines_to_ini の"
                            "キーが空の件は値も空にしてください"
                        )
                    continue
                if not self._is_data_key(key):
                    raise AslRuntimeError(
                        f"line {line}: json_lines_to_ini の"
                        f"キー '{key}' は使えません"
                    )
                if key in entries:
                    raise AslRuntimeError(
                        f"line {line}: json_lines_to_ini の"
                        f"セクション '{section}' のキー "
                        f"'{key}' が重なっています"
                    )
                if value != value.strip():
                    raise AslRuntimeError(
                        f"line {line}: json_lines_to_ini の"
                        f"セクション '{section}' のキー "
                        f"'{key}' の値の前後に空白は"
                        "入れられません"
                    )
                entries[key] = value
            return self._to_ini(converted_ini, line)
        if name == "json_lines_keys":
            text = self._require_string(values[0], line, name)
            keys: list[str] = []
            for index, item in enumerate(
                self._parse_json_lines_text(text, line), start=1
            ):
                if not isinstance(item, dict):
                    raise AslRuntimeError(
                        f"line {line}: json_lines_keys の "
                        f"{index} 件目は辞書で書いてください"
                    )
                for key in item:
                    if key not in keys:
                        keys.append(key)
            return keys
        if name in (
            "markdown_table_header",
            "count_markdown_table_columns",
        ):
            text = self._require_string(values[0], line, name)
            header = self._parse_markdown_table(text, line)[0]
            if name == "markdown_table_header":
                return header
            return len(header)
        if name == "count_ini_sections":
            text = self._require_string(values[0], line, name)
            return len(self._parse_ini(text, line))
        if name in ("count_toml_keys", "toml_sections"):
            text = self._require_string(values[0], line, name)
            parsed_toml = self._parse_toml(text, line)
            if name == "count_toml_keys":
                return len(parsed_toml)
            return [
                key
                for key, value in parsed_toml.items()
                if isinstance(value, dict)
            ]
        if name in (
            "csv_to_json_lines",
            "json_lines_to_csv",
            "ini_to_csv",
            "csv_to_ini",
        ):
            delimiter = self._csv_delimiter(name, values, line)
            text = self._require_string(values[0], line, name)
            if name == "csv_to_json_lines":
                rows = self._parse_csv_rows(text, line, delimiter)
                records = self._csv_records(rows, line)
                return self._check_data_text_result(
                    "".join(
                        f"{self._dump_json(record, line)}\n"
                        for record in records
                    ),
                    line,
                    name,
                )
            if name == "json_lines_to_csv":
                items = self._parse_json_lines_text(text, line)
                if not items:
                    return ""
                if all(isinstance(item, dict) for item in items):
                    return self._to_csv_records_text(
                        items, line, name, delimiter
                    )
                if all(isinstance(item, list) for item in items):
                    return self._to_csv_text(
                        items, line, name, delimiter
                    )
                raise AslRuntimeError(
                    f"line {line}: json_lines_to_csv の要素は"
                    "辞書だけかリストだけにそろえてください"
                )
            if name == "ini_to_csv":
                parsed_ini = self._parse_ini(text, line)
                fields = [["section", "key", "value"]]
                for section, entries in parsed_ini.items():
                    if not entries:
                        fields.append([section, "", ""])
                    for key, value in entries.items():
                        fields.append([section, key, value])
                return self._csv_text(fields, delimiter)
            rows = [
                row
                for row, _ in self._parse_csv_rows(
                    text, line, delimiter
                )
            ]
            if not rows or rows[0] != ["section", "key", "value"]:
                raise AslRuntimeError(
                    f"line {line}: csv_to_ini の見出しは"
                    "section,key,value で書いてください"
                )
            converted: dict[str, dict[str, str]] = {}
            for section, key, value in rows[1:]:
                if not self._is_ini_section(section):
                    raise AslRuntimeError(
                        f"line {line}: csv_to_ini のセクション名 "
                        f"'{section}' は使えません"
                    )
                entries = converted.setdefault(section, {})
                if not key:
                    if value:
                        raise AslRuntimeError(
                            f"line {line}: csv_to_ini のキーが"
                            "空の行は値も空にしてください"
                        )
                    continue
                if not self._is_data_key(key):
                    raise AslRuntimeError(
                        f"line {line}: csv_to_ini のキー "
                        f"'{key}' は使えません"
                    )
                if key in entries:
                    raise AslRuntimeError(
                        f"line {line}: csv_to_ini のセクション "
                        f"'{section}' のキー '{key}' が"
                        "重なっています"
                    )
                if value != value.strip():
                    raise AslRuntimeError(
                        f"line {line}: csv_to_ini のセクション "
                        f"'{section}' のキー '{key}' の値の"
                        "前後に空白は入れられません"
                    )
                entries[key] = value
            return self._to_ini(converted, line)
        if name == "markdown_table_to_json_lines":
            text = self._require_string(values[0], line, name)
            table_rows = self._parse_markdown_table(text, line)
            records = self._csv_records(
                [
                    (row, number)
                    for number, row in enumerate(table_rows, start=1)
                ],
                line,
                label="Markdown 表",
            )
            return self._check_data_text_result(
                "".join(
                    f"{self._dump_json(record, line)}\n"
                    for record in records
                ),
                line,
                name,
            )
        if name == "json_lines_to_markdown_table":
            text = self._require_string(values[0], line, name)
            items = self._parse_json_lines_text(text, line)
            if not items:
                return ""
            if all(isinstance(item, dict) for item in items):
                return self._records_to_markdown_table(
                    items, line, name=name
                )
            if all(isinstance(item, list) for item in items):
                return self._to_markdown_table(
                    items, line, name=name
                )
            raise AslRuntimeError(
                f"line {line}: json_lines_to_markdown_table の"
                "要素は辞書だけかリストだけにそろえてください"
            )
        if name in ("reverse_json_lines", "count_json_lines"):
            text = self._require_string(values[0], line, name)
            items = self._parse_json_lines_text(text, line)
            if name == "count_json_lines":
                return len(items)
            return self._check_data_text_result(
                "".join(
                    f"{self._dump_json(item, line)}\n"
                    for item in reversed(items)
                ),
                line,
                name,
            )
        if name == "reverse_key_values":
            text = self._require_string(values[0], line, name)
            parsed_kv = self._parse_key_values(text, line)
            return self._to_key_values(
                dict(reversed(parsed_kv.items())), line
            )
        if name == "reverse_query_string":
            text = self._require_string(values[0], line, name)
            parsed_qs = self._parse_query_string(text, line)
            return self._to_query_string(
                dict(reversed(parsed_qs.items())), line
            )
        if name in ("count_ini_keys", "ini_key_counts"):
            text = self._require_string(values[0], line, name)
            parsed_ini = self._parse_ini(text, line)
            if name == "count_ini_keys":
                return sum(
                    len(entries) for entries in parsed_ini.values()
                )
            return {
                section: len(entries)
                for section, entries in parsed_ini.items()
            }
        if name == "toml_keys":
            text = self._require_string(values[0], line, name)
            return list(self._parse_toml(text, line).keys())
        if name == "ini_to_toml":
            text = self._require_string(values[0], line, name)
            return self._to_toml(self._parse_ini(text, line), line)
        if name == "toml_to_ini":
            text = self._require_string(values[0], line, name)
            parsed_toml = self._parse_toml(text, line)
            for section, entries in parsed_toml.items():
                if not isinstance(entries, dict):
                    raise AslRuntimeError(
                        f"line {line}: toml_to_ini の '{section}' は"
                        "表（辞書）で書いてください"
                    )
                for key, value in entries.items():
                    if isinstance(value, (list, dict)):
                        raise AslRuntimeError(
                            f"line {line}: toml_to_ini の"
                            f"セクション '{section}' のキー '{key}' の"
                            "値は文字列か数値か真偽値だけです"
                        )
            return self._to_ini(parsed_toml, line)
        if name == "query_string_to_key_values":
            text = self._require_string(values[0], line, name)
            parsed_qs = self._parse_query_string(text, line)
            for key, value in parsed_qs.items():
                if value != value.strip():
                    raise AslRuntimeError(
                        f"line {line}: query_string_to_key_values の"
                        f"キー '{key}' の値の前後に空白は"
                        "入れられません"
                    )
            return self._to_key_values(parsed_qs, line)
        if name == "key_values_to_query_string":
            text = self._require_string(values[0], line, name)
            return self._to_query_string(
                self._parse_key_values(text, line), line
            )
        if name == "format_key_values":
            text = self._require_string(values[0], line, name)
            return self._to_key_values(
                self._parse_key_values(text, line), line
            )
        if name in ("format_json_lines", "sort_json_lines"):
            text = self._require_string(values[0], line, name)
            items = self._parse_json_lines_text(text, line)
            lines = [self._dump_json(item, line) for item in items]
            if name == "sort_json_lines":
                lines.sort()
            return self._check_data_text_result(
                "".join(f"{item}\n" for item in lines), line, name
            )
        if name in (
            "transpose_markdown_table",
            "reverse_markdown_table_rows",
            "count_markdown_table_rows",
        ):
            text = self._require_string(values[0], line, name)
            table_rows = self._parse_markdown_table(text, line)
            if name == "count_markdown_table_rows":
                return len(table_rows) - 1
            if name == "transpose_markdown_table":
                table_rows = [
                    list(column) for column in zip(*table_rows, strict=False)
                ]
            else:
                table_rows = [
                    table_rows[0],
                    *reversed(table_rows[1:]),
                ]
            return self._to_markdown_table(table_rows, line, name=name)
        if name in ("reverse_csv_columns", "count_csv_rows"):
            delimiter = self._csv_delimiter(name, values, line)
            text = self._require_string(values[0], line, name)
            parsed_rows = [
                row
                for row, _ in self._parse_csv_rows(
                    text, line, delimiter
                )
            ]
            if name == "count_csv_rows":
                return max(len(parsed_rows) - 1, 0)
            if not parsed_rows:
                return ""
            return self._csv_text(
                [list(reversed(row)) for row in parsed_rows],
                delimiter,
            )
        if name == "ini_sections":
            text = self._require_string(values[0], line, name)
            return list(self._parse_ini(text, line).keys())
        if name in ("toml_to_json", "query_string_to_json"):
            text = self._require_string(values[0], line, name)
            indent = self._json_indent(name, values, line)
            parsed_value = (
                self._parse_toml(text, line)
                if name == "toml_to_json"
                else self._parse_query_string(text, line)
            )
            return self._dump_json(parsed_value, line, indent=indent)
        if name in ("json_to_toml", "json_to_query_string"):
            text = self._require_string(values[0], line, name)
            value = self._parse_json_text(text, line)
            if not isinstance(value, dict):
                raise AslRuntimeError(
                    f"line {line}: {name} に渡せるのは"
                    "辞書の JSON だけです"
                )
            if name == "json_to_toml":
                return self._to_toml(value, line)
            return self._to_query_string(value, line)
        if name in ("format_toml", "sort_toml"):
            text = self._require_string(values[0], line, name)
            parsed_toml = self._parse_toml(text, line)
            if name == "sort_toml":
                sorted_toml = self._sorted_data_value(parsed_toml)
                assert isinstance(sorted_toml, dict)
                parsed_toml = sorted_toml
            return self._to_toml(parsed_toml, line)
        if name == "markdown_table_to_json":
            text = self._require_string(values[0], line, name)
            indent = self._json_indent(name, values, line)
            table_rows = self._parse_markdown_table(text, line)
            records = self._csv_records(
                [
                    (row, number)
                    for number, row in enumerate(table_rows, start=1)
                ],
                line,
                label="Markdown 表",
            )
            return self._dump_json(records, line, indent=indent)
        if name == "json_to_markdown_table":
            text = self._require_string(values[0], line, name)
            value = self._parse_json_text(text, line)
            if not isinstance(value, list):
                raise AslRuntimeError(
                    f"line {line}: json_to_markdown_table に渡せるのは"
                    "リストの JSON だけです"
                )
            if not value:
                return ""
            if all(isinstance(item, dict) for item in value):
                return self._records_to_markdown_table(value, line)
            if all(isinstance(item, list) for item in value):
                return self._to_markdown_table(
                    value, line, name="json_to_markdown_table"
                )
            raise AslRuntimeError(
                f"line {line}: json_to_markdown_table の要素は辞書だけか"
                "リストだけにそろえてください"
            )
        if name == "format_markdown_table":
            text = self._require_string(values[0], line, name)
            return self._to_markdown_table(
                self._parse_markdown_table(text, line), line
            )
        if name in ("sort_markdown_table", "markdown_table_column"):
            text = self._require_string(values[0], line, name)
            table_rows = self._parse_markdown_table(text, line)
            index = self._table_column_index(
                table_rows[0], values[1], line, name
            )
            if name == "markdown_table_column":
                return [row[index] for row in table_rows[1:]]
            body = sorted(
                table_rows[1:], key=lambda row: row[index]
            )
            return self._to_markdown_table(
                [table_rows[0], *body], line
            )
        if name in ("transpose_csv", "reverse_csv_rows"):
            delimiter = self._csv_delimiter(name, values, line)
            text = self._require_string(values[0], line, name)
            parsed_rows = [
                row for row, _ in self._parse_csv_rows(
                    text, line, delimiter
                )
            ]
            if not parsed_rows:
                return ""
            if name == "transpose_csv":
                parsed_rows = [
                    list(column) for column in zip(*parsed_rows, strict=False)
                ]
            else:
                parsed_rows = [
                    parsed_rows[0],
                    *reversed(parsed_rows[1:]),
                ]
            return self._csv_text(parsed_rows, delimiter)
        if name == "is_valid_toml":
            text = self._require_string(values[0], line, name)
            try:
                self._parse_toml(text, line)
            except AslRuntimeError:
                return False
            return True
        if name == "parse_toml":
            text = self._require_string(values[0], line, name)
            return self._parse_toml(text, line)
        if name == "to_toml":
            target = self._require_dict(values[0], line, name)
            return self._to_toml(target, line)
        if name in ("ini_to_json", "key_values_to_json"):
            text = self._require_string(values[0], line, name)
            indent = self._json_indent(name, values, line)
            parsed = (
                self._parse_ini(text, line)
                if name == "ini_to_json"
                else self._parse_key_values(text, line)
            )
            return self._dump_json(parsed, line, indent=indent)
        if name in ("json_to_ini", "json_to_key_values"):
            text = self._require_string(values[0], line, name)
            value = self._parse_json_text(text, line)
            if not isinstance(value, dict):
                raise AslRuntimeError(
                    f"line {line}: {name} に渡せるのは"
                    "辞書の JSON だけです"
                )
            if name == "json_to_ini":
                return self._to_ini(value, line)
            return self._to_key_values(value, line)
        if name in ("format_ini", "sort_ini"):
            text = self._require_string(values[0], line, name)
            parsed_ini = self._parse_ini(text, line)
            if name == "sort_ini":
                parsed_ini = {
                    section: dict(sorted(entries.items()))
                    for section, entries in sorted(parsed_ini.items())
                }
            return self._to_ini(parsed_ini, line)
        if name == "sort_key_values":
            text = self._require_string(values[0], line, name)
            parsed_kv = self._parse_key_values(text, line)
            return self._to_key_values(
                dict(sorted(parsed_kv.items())), line
            )
        if name == "format_query_string":
            text = self._require_string(values[0], line, name)
            parsed_qs = self._parse_query_string(text, line)
            return self._to_query_string(
                dict(sorted(parsed_qs.items())), line
            )
        if name == "csv_column":
            return self._csv_column(values, line)
        if name == "markdown_table_shape":
            text = self._require_string(values[0], line, name)
            rows = self._parse_markdown_table(text, line)
            return {"rows": len(rows), "columns": len(rows[0])}
        if name in (
            "is_valid_query_string",
            "is_valid_key_values",
            "is_valid_markdown_table",
            "is_valid_ini",
        ):
            text = self._require_string(values[0], line, name)
            try:
                if name == "is_valid_query_string":
                    self._parse_query_string(text, line)
                elif name == "is_valid_key_values":
                    self._parse_key_values(text, line)
                elif name == "is_valid_markdown_table":
                    self._parse_markdown_table(text, line)
                else:
                    self._parse_ini(text, line)
            except AslRuntimeError:
                return False
            return True
        if name == "parse_ini":
            text = self._require_string(values[0], line, name)
            return self._parse_ini(text, line)
        if name == "to_ini":
            target = self._require_dict(values[0], line, name)
            return self._to_ini(target, line)
        if name == "json_lines_to_json":
            text = self._require_string(values[0], line, name)
            items = self._parse_json_lines_text(text, line)
            indent = self._json_indent(name, values, line)
            return self._dump_json(items, line, indent=indent)
        if name == "json_to_json_lines":
            text = self._require_string(values[0], line, name)
            value = self._parse_json_text(text, line)
            if not isinstance(value, list):
                raise AslRuntimeError(
                    f"line {line}: json_to_json_lines に渡せるのは"
                    "リストの JSON だけです"
                )
            lines = [
                self._dump_json(item, line) for item in value
            ]
            return "".join(f"{item}\n" for item in lines)
        if name == "json_depth":
            return self._json_depth(values[0], line)
        if name in (
            "csv_to_markdown_table",
            "markdown_table_to_csv",
            "format_csv",
        ):
            delimiter = self._csv_delimiter(name, values, line)
            text = self._require_string(values[0], line, name)
            if name == "markdown_table_to_csv":
                rows = self._parse_markdown_table(text, line)
                return self._to_csv_text(
                    rows, line, name, delimiter
                )
            parsed = self._parse_csv_rows(text, line, delimiter)
            rows = [row for row, _ in parsed]
            if name == "format_csv":
                return self._csv_text(rows, delimiter)
            return self._to_markdown_table(rows, line)
        if name == "sort_csv":
            return self._sort_csv(values, line)
        if name in ("csv_to_json", "json_to_csv"):
            delimiter = self._csv_delimiter(name, values, line)
            text = self._require_string(values[0], line, name)
            if name == "csv_to_json":
                rows = self._parse_csv_rows(text, line, delimiter)
                records = self._csv_records(rows, line)
                return self._dump_json(records, line, indent=2)
            value = self._parse_json_text(text, line)
            if not isinstance(value, list):
                raise AslRuntimeError(
                    f"line {line}: json_to_csv に渡せるのは"
                    "リストの JSON だけです"
                )
            if not value:
                return ""
            if all(isinstance(item, dict) for item in value):
                return self._to_csv_records_text(
                    value, line, name, delimiter
                )
            if all(isinstance(item, list) for item in value):
                return self._to_csv_text(
                    value, line, name, delimiter
                )
            raise AslRuntimeError(
                f"line {line}: json_to_csv の要素は辞書だけか"
                "リストだけにそろえてください"
            )
        if name == "parse_query_string":
            text = self._require_string(values[0], line, name)
            return self._parse_query_string(text, line)
        if name == "to_query_string":
            target = self._require_dict(values[0], line, name)
            return self._to_query_string(target, line)
        if name == "parse_key_values":
            text = self._require_string(values[0], line, name)
            return self._parse_key_values(text, line)
        if name == "to_key_values":
            target = self._require_dict(values[0], line, name)
            return self._to_key_values(target, line)
        if name == "parse_markdown_table":
            text = self._require_string(values[0], line, name)
            return self._parse_markdown_table(text, line)
        rows = self._require_list(values[0], line, name)
        return self._to_markdown_table(rows, line)

    @staticmethod
    def _check_data_text_result(
        text: str, line: int, name: str
    ) -> str:
        # 🧾 生成した文字列が上限を超えたら、黙って返さず知らせる。
        if len(text) > _TEXT_RESULT_LIMIT:
            raise AslRuntimeError(
                f"line {line}: {name} の結果は "
                f"{_TEXT_RESULT_LIMIT} 文字までです"
            )
        return text

    @classmethod
    def _sorted_data_value(cls, value: object) -> object:
        # 🧾 辞書のキーを入れ子も含めて文字コード順に並び替えた
        # 写しを返す。リストの中の辞書も同じ決まりで並び替え、
        # リスト自体の順は変えない。
        if isinstance(value, dict):
            return {
                key: cls._sorted_data_value(value[key])
                for key in sorted(value)
            }
        if isinstance(value, list):
            return [cls._sorted_data_value(item) for item in value]
        return value

    @staticmethod
    def _table_column_index(
        header: list[str], column: object, line: int, name: str
    ) -> int:
        # 🧾 列は見出しの名前か 0 始まりの位置で指定する。
        if isinstance(column, str):
            if column not in header:
                raise AslRuntimeError(
                    f"line {line}: {name} の列 '{column}' は"
                    "見出しにありません"
                )
            return header.index(column)
        if _is_number(column) and not isinstance(column, bool) and (
            not isinstance(column, float) or column.is_integer()
        ):
            index = int(column)
            if not 0 <= index < len(header):
                raise AslRuntimeError(
                    f"line {line}: {name} の列の位置は 0 から "
                    f"{len(header) - 1} までです"
                )
            return index
        raise AslRuntimeError(
            f"line {line}: {name} の列は見出しの名前か"
            "0 始まりの位置で書いてください"
        )

    def _records_to_markdown_table(
        self,
        records: list[object],
        line: int,
        name: str = "json_to_markdown_table",
    ) -> str:
        # 🧾 辞書のリストを見出し行付きの Markdown 表にする。
        # 見出しはキーが最初に現れた順に集め、無いキーの場所は
        # 空の値にする（CSV の records と同じ決まり）。
        header: list[str] = []
        for record in records:
            assert isinstance(record, dict)
            for key in record:
                if not key:
                    raise AslRuntimeError(
                        f"line {line}: {name} の"
                        "見出しになるキーは空にできません"
                    )
                if key not in header:
                    header.append(key)
        if not header:
            raise AslRuntimeError(
                f"line {line}: {name} には"
                "見出しになるキーがありません"
            )
        rows: list[object] = [header]
        for record in records:
            assert isinstance(record, dict)
            rows.append([record.get(key, "") for key in header])
        return self._to_markdown_table(rows, line, name=name)

    @staticmethod
    def _data_scalar_text(
        value: object, line: int, name: str, place: str
    ) -> str:
        # 🧾 1 つの値として書けるのは文字列・数値・真偽値だけ。
        # 真偽値は true / false、数値は表示形式で書く。
        if isinstance(value, str):
            text = value
        elif isinstance(value, bool):
            text = "true" if value else "false"
        elif _is_number(value):
            if isinstance(value, float) and not math.isfinite(value):
                raise AslRuntimeError(
                    f"line {line}: {name} の{place}の数値が"
                    "大きすぎます"
                )
            try:
                text = str(value)
            except ValueError:
                raise AslRuntimeError(
                    f"line {line}: {name} の{place}の数値が"
                    "大きすぎます"
                ) from None
        else:
            raise AslRuntimeError(
                f"line {line}: {name} の{place}に書けるのは"
                "文字列か数値か真偽値だけです"
            )
        if any(ord(char) < 32 or ord(char) == 127 for char in text):
            raise AslRuntimeError(
                f"line {line}: {name} の{place}に書けない文字が"
                "含まれています"
            )
        return text

    def _parse_query_string(
        self, text: str, line: int
    ) -> dict[str, str]:
        # 🧾 先頭の ? は 1 つだけ読み飛ばす。+ は空白、%XX は
        # UTF-8 のバイトとして読む。= の無い組は空の値にし、
        # 空の組・空のキー・重なったキー・# 以降は知らせる。
        if text.startswith("?"):
            text = text[1:]
        if not text:
            return {}
        if "#" in text:
            raise AslRuntimeError(
                f"line {line}: parse_query_string に # は"
                "入れられません"
            )
        result: dict[str, str] = {}
        for part in text.split("&"):
            if not part:
                raise AslRuntimeError(
                    f"line {line}: parse_query_string の組は"
                    "空にできません"
                )
            raw_key, separator, raw_value = part.partition("=")
            key = self._decode_query_part(raw_key, line)
            value = (
                self._decode_query_part(raw_value, line)
                if separator
                else ""
            )
            if not key:
                raise AslRuntimeError(
                    f"line {line}: parse_query_string のキーは"
                    "空にできません"
                )
            if key in result:
                raise AslRuntimeError(
                    f"line {line}: parse_query_string のキー "
                    f"'{key}' が重なっています"
                )
            result[key] = value
        return result

    @staticmethod
    def _decode_query_part(text: str, line: int) -> str:
        # 🧾 % の後ろは 16 進数 2 桁で、復号した中身は UTF-8
        # として読めるものだけを受け付ける。
        if re.search(r"%(?![0-9A-Fa-f]{2})", text):
            raise AslRuntimeError(
                f"line {line}: parse_query_string の % の形が"
                "違います"
            )
        try:
            decoded = unquote_plus(text, errors="strict")
        except UnicodeDecodeError:
            raise AslRuntimeError(
                f"line {line}: parse_query_string を UTF-8 として"
                "読めません"
            ) from None
        if any(
            ord(char) < 32 or ord(char) == 127 for char in decoded
        ):
            raise AslRuntimeError(
                f"line {line}: parse_query_string に書けない文字が"
                "含まれています"
            )
        return decoded

    def _to_query_string(
        self, target: dict, line: int
    ) -> str:
        # 🧾 キーと値を URL に置ける形に変え、空白は + にする。
        # 空の辞書は空の文字列。キーの順は入れた順のまま。
        parts: list[str] = []
        for key, value in target.items():
            if not key or any(
                ord(char) < 32 or ord(char) == 127 for char in key
            ):
                raise AslRuntimeError(
                    f"line {line}: to_query_string のキーは"
                    "空や書けない文字にできません"
                )
            text = self._data_scalar_text(
                value, line, "to_query_string", f"キー '{key}' の値"
            )
            parts.append(
                f"{quote_plus(key, safe='')}="
                f"{quote_plus(text, safe='')}"
            )
        return self._check_data_text_result(
            "&".join(parts), line, "to_query_string"
        )

    def _parse_key_values(
        self, text: str, line: int
    ) -> dict[str, str]:
        # 🧾 1 行に 1 組を「キー=値」で書く。空行と # で始まる行は
        # 読み飛ばし、キーと値の前後の空白は取り除く。値の中の
        # = や # はそのまま残す。
        result: dict[str, str] = {}
        for number, row in enumerate(text.splitlines(), start=1):
            stripped = row.strip()
            if not stripped or stripped.startswith("#"):
                continue
            raw_key, separator, raw_value = row.partition("=")
            key = raw_key.strip()
            if not separator or not self._is_data_key(key):
                raise AslRuntimeError(
                    f"line {line}: parse_key_values の {number} 行目は"
                    "「キー=値」の形で書いてください"
                )
            if key in result:
                raise AslRuntimeError(
                    f"line {line}: parse_key_values のキー '{key}' が"
                    f"重なっています（{number} 行目）"
                )
            result[key] = raw_value.strip()
        return result

    def _to_key_values(self, target: dict, line: int) -> str:
        # 🧾 辞書を「キー=値」の行にし、各行の後ろに改行を付ける。
        # 空の辞書は空の文字列。
        lines: list[str] = []
        for key, value in target.items():
            if not self._is_data_key(key):
                raise AslRuntimeError(
                    f"line {line}: to_key_values のキー '{key}' は"
                    "使えません"
                )
            text = self._data_scalar_text(
                value, line, "to_key_values", f"キー '{key}' の値"
            )
            lines.append(f"{key}={text}\n")
        return self._check_data_text_result(
            "".join(lines), line, "to_key_values"
        )

    @staticmethod
    def _is_data_key(key: str) -> bool:
        # 🧾 キーと値の行で使うキーは、空でなく、空白・#・= や
        # 書けない文字を含まないものにする。
        return bool(key) and not any(
            char.isspace()
            or char in "#="
            or ord(char) < 32
            or ord(char) == 127
            for char in key
        )

    def _parse_markdown_table(
        self, text: str, line: int
    ) -> list[list[str]]:
        # 🧾 1 行目を見出し、2 行目を --- の区切りとして読む。
        # 前後の空行は読み飛ばし、両端の | は有っても無くても
        # よい。セルの前後の空白は取り除き、\| は | そのもの。
        rows = text.splitlines()
        while rows and not rows[0].strip():
            rows.pop(0)
        while rows and not rows[-1].strip():
            rows.pop()
        if len(rows) < 2:
            raise AslRuntimeError(
                f"line {line}: parse_markdown_table には見出しと"
                "区切りの行が必要です"
            )
        parsed: list[list[str]] = []
        for number, row in enumerate(rows, start=1):
            if not row.strip():
                raise AslRuntimeError(
                    f"line {line}: parse_markdown_table の "
                    f"{number} 行目は空にできません"
                )
            cells = self._markdown_cells(row)
            if not cells:
                raise AslRuntimeError(
                    f"line {line}: parse_markdown_table の "
                    f"{number} 行目にセルがありません"
                )
            if parsed and len(cells) != len(parsed[0]):
                raise AslRuntimeError(
                    f"line {line}: parse_markdown_table の "
                    f"{number} 行目は {len(cells)} 列ですが、"
                    f"最初の行は {len(parsed[0])} 列です"
                )
            parsed.append(cells)
        if not all(
            re.fullmatch(r":?-{3,}:?", cell) for cell in parsed[1]
        ):
            raise AslRuntimeError(
                f"line {line}: parse_markdown_table の 2 行目は"
                "--- の区切りで書いてください"
            )
        return [parsed[0], *parsed[2:]]

    @staticmethod
    def _markdown_cells(row: str) -> list[str]:
        # 🧾 逃がしていない | で分け、両端の空の部分だけを取り除く。
        text = row.strip()
        cells: list[str] = []
        current: list[str] = []
        index = 0
        while index < len(text):
            char = text[index]
            if char == "\\" and index + 1 < len(text) and (
                text[index + 1] == "|"
            ):
                current.append("|")
                index += 2
            elif char == "|":
                cells.append("".join(current).strip())
                current = []
                index += 1
            else:
                current.append(char)
                index += 1
        cells.append("".join(current).strip())
        if text.startswith("|") and cells and not cells[0]:
            cells.pop(0)
        if (
            text.endswith("|")
            and not text.endswith("\\|")
            and cells
            and not cells[-1]
        ):
            cells.pop()
        return cells

    def _to_markdown_table(
        self,
        rows: list[object],
        line: int,
        name: str = "to_markdown_table",
    ) -> str:
        # 🧾 行のリストの 1 行目を見出しにし、2 行目に --- の
        # 区切りを入れる。空のリストは空の文字列。セル中の | は
        # \| に変え、改行を含む値は知らせる。
        if not rows:
            return ""
        fields: list[list[str]] = []
        for index, row in enumerate(rows, start=1):
            if not isinstance(row, list):
                raise AslRuntimeError(
                    f"line {line}: {name} の {index} 行目は"
                    "リストで書いてください"
                )
            if not row:
                raise AslRuntimeError(
                    f"line {line}: {name} の {index} 行目は"
                    "空のリストにできません"
                )
            if fields and len(row) != len(fields[0]):
                raise AslRuntimeError(
                    f"line {line}: {name} の {index} 行目は "
                    f"{len(row)} 列ですが、最初の行は "
                    f"{len(fields[0])} 列です"
                )
            fields.append(
                [
                    self._data_scalar_text(
                        value,
                        line,
                        name,
                        f"{index} 行目 {column} 列目",
                    ).replace("|", "\\|")
                    for column, value in enumerate(row, start=1)
                ]
            )
        lines = [
            "| " + " | ".join(fields[0]) + " |",
            "| " + " | ".join("---" for _ in fields[0]) + " |",
        ]
        lines.extend(
            "| " + " | ".join(row) + " |" for row in fields[1:]
        )
        return self._check_data_text_result(
            "".join(f"{text}\n" for text in lines),
            line,
            name,
        )

    def _parse_ini(
        self, text: str, line: int
    ) -> dict[str, dict[str, str]]:
        # 🧾 [セクション] の見出しと「キー=値」の行を読む。空行と
        # # / ; で始まる行は読み飛ばし、前後の空白は取り除く。
        # セクションの外のキー、重なったセクションやキーは
        # 知らせる。値は変換せず文字列のままにする。
        result: dict[str, dict[str, str]] = {}
        current: dict[str, str] | None = None
        for number, row in enumerate(text.splitlines(), start=1):
            stripped = row.strip()
            if not stripped or stripped[0] in "#;":
                continue
            if stripped.startswith("["):
                if not stripped.endswith("]") or len(stripped) < 3:
                    raise AslRuntimeError(
                        f"line {line}: parse_ini の {number} 行目は"
                        "「[セクション]」の形で書いてください"
                    )
                section = stripped[1:-1].strip()
                if not self._is_ini_section(section):
                    raise AslRuntimeError(
                        f"line {line}: parse_ini のセクション名 "
                        f"'{section}' は使えません"
                        f"（{number} 行目）"
                    )
                if section in result:
                    raise AslRuntimeError(
                        f"line {line}: parse_ini のセクション "
                        f"'{section}' が重なっています"
                        f"（{number} 行目）"
                    )
                current = {}
                result[section] = current
                continue
            raw_key, separator, raw_value = row.partition("=")
            key = raw_key.strip()
            if current is None:
                raise AslRuntimeError(
                    f"line {line}: parse_ini の {number} 行目は"
                    "セクションの外に書けません"
                )
            if not separator or not self._is_data_key(key):
                raise AslRuntimeError(
                    f"line {line}: parse_ini の {number} 行目は"
                    "「キー=値」の形で書いてください"
                )
            if key in current:
                raise AslRuntimeError(
                    f"line {line}: parse_ini のキー '{key}' が"
                    f"重なっています（{number} 行目）"
                )
            current[key] = raw_value.strip()
        return result

    def _to_ini(self, target: dict, line: int) -> str:
        # 🧾 セクション名をキー、キーと値の辞書を値とする辞書を
        # INI 文字列にする。セクションの間には空行を 1 行入れ、
        # 各行の後ろに改行を付ける。空の辞書は空の文字列。
        blocks: list[str] = []
        for section, entries in target.items():
            if not self._is_ini_section(section):
                raise AslRuntimeError(
                    f"line {line}: to_ini のセクション名 "
                    f"'{section}' は使えません"
                )
            if not isinstance(entries, dict):
                raise AslRuntimeError(
                    f"line {line}: to_ini のセクション "
                    f"'{section}' の値は辞書で書いてください"
                )
            lines = [f"[{section}]"]
            for key, value in entries.items():
                if not self._is_data_key(key):
                    raise AslRuntimeError(
                        f"line {line}: to_ini のキー '{key}' は"
                        "使えません"
                    )
                text = self._data_scalar_text(
                    value,
                    line,
                    "to_ini",
                    f"セクション '{section}' のキー '{key}' の値",
                )
                lines.append(f"{key}={text}")
            blocks.append("\n".join(lines) + "\n")
        return self._check_data_text_result(
            "\n".join(blocks), line, "to_ini"
        )

    @staticmethod
    def _is_ini_section(section: str) -> bool:
        # 🧾 セクション名は空でなく、角括弧や書けない文字を
        # 含まないものにする（空白は中だけならよい）。
        return (
            bool(section)
            and section == section.strip()
            and not any(
                char in "[]"
                or ord(char) < 32
                or ord(char) == 127
                for char in section
            )
        )

    def _parse_toml(self, text: str, line: int) -> dict:
        # 🧾 TOML を辞書にする。日付・時刻は ISO 形式の文字列に
        # 直し、有限でない数値は知らせる（新しい値の型は作らない）。
        try:
            value = tomllib.loads(text)
        except tomllib.TOMLDecodeError as error:
            detail = str(error)
            match = re.search(
                r"\(at line (\d+), column (\d+)\)", detail
            )
            place = (
                f"（TOML の {match.group(1)} 行目 "
                f"{match.group(2)} 列目付近）"
                if match
                else ""
            )
            raise AslRuntimeError(
                f"line {line}: TOML として読めません{place}"
            ) from None
        except RecursionError:
            raise AslRuntimeError(
                f"line {line}: TOML の入れ子が深すぎます"
            ) from None
        converted = self._toml_value(value, line)
        self._check_json_value(converted, line)
        assert isinstance(converted, dict)
        return converted

    def _toml_value(self, value: object, line: int) -> object:
        # 🧾 日時・日付・時刻は文字列にし、入れ子も同じ決まりで
        # 直す。有限でない数値は _check_json_value が知らせる。
        if isinstance(value, dict):
            return {
                key: self._toml_value(item, line)
                for key, item in value.items()
            }
        if isinstance(value, list):
            return [self._toml_value(item, line) for item in value]
        if isinstance(
            value, (datetime.datetime, datetime.date, datetime.time)
        ):
            return value.isoformat()
        return value

    def _to_toml(self, target: dict, line: int) -> str:
        # 🧾 辞書を TOML 文字列にする。値だけの組を先に書き、
        # 辞書は [表]、辞書のリストは [[表]] の見出しで書く。
        # 空の辞書は空の文字列。
        lines: list[str] = []
        self._toml_table(target, [], lines, line, set())
        if not lines:
            return ""
        return self._check_data_text_result(
            "\n".join(lines) + "\n", line, "to_toml"
        )

    def _toml_table(
        self,
        table: dict,
        path: list[str],
        lines: list[str],
        line: int,
        seen: set[int],
    ) -> None:
        # 🧾 1 つの表を書く。自分自身を含む辞書は知らせる。
        if id(table) in seen:
            raise AslRuntimeError(
                f"line {line}: 自分自身を含む値は TOML に"
                "できません"
            )
        seen.add(id(table))
        try:
            deferred: list[tuple[str, object]] = []
            for key, value in table.items():
                if isinstance(value, dict) or (
                    isinstance(value, list)
                    and value
                    and all(isinstance(item, dict) for item in value)
                ):
                    deferred.append((key, value))
                else:
                    lines.append(
                        f"{self._toml_key(key)} = "
                        f"{self._toml_inline(value, line, seen)}"
                    )
            for key, value in deferred:
                if lines and lines[-1]:
                    lines.append("")
                if isinstance(value, dict):
                    lines.append(
                        f"[{self._toml_path([*path, key])}]"
                    )
                    self._toml_table(
                        value, [*path, key], lines, line, seen
                    )
                else:
                    assert isinstance(value, list)
                    for item in value:
                        if lines and lines[-1]:
                            lines.append("")
                        lines.append(
                            f"[[{self._toml_path([*path, key])}]]"
                        )
                        self._toml_table(
                            item, [*path, key], lines, line, seen
                        )
        finally:
            seen.discard(id(table))

    def _toml_inline(
        self, value: object, line: int, seen: set[int]
    ) -> str:
        # 🧾 1 行の中に書く値。文字列は引用符で囲んで逃がし、
        # リストは [ ]、辞書は { } の中に入れる。
        if isinstance(value, str):
            return self._toml_string(value)
        if isinstance(value, bool):
            return "true" if value else "false"
        if _is_number(value):
            if isinstance(value, float) and not math.isfinite(value):
                raise AslRuntimeError(
                    f"line {line}: 大きすぎる数値は TOML に"
                    "できません"
                )
            try:
                return repr(value)
            except ValueError:
                raise AslRuntimeError(
                    f"line {line}: 数値が大きすぎて TOML に"
                    "できません"
                ) from None
        if isinstance(value, (list, dict)):
            if id(value) in seen:
                raise AslRuntimeError(
                    f"line {line}: 自分自身を含む値は TOML に"
                    "できません"
                )
            seen.add(id(value))
            try:
                if isinstance(value, list):
                    inner = ", ".join(
                        self._toml_inline(item, line, seen)
                        for item in value
                    )
                    return f"[{inner}]"
                inner = ", ".join(
                    f"{self._toml_key(key)} = "
                    f"{self._toml_inline(item, line, seen)}"
                    for key, item in value.items()
                )
                return "{" + inner + "}"
            finally:
                seen.discard(id(value))
        raise AslRuntimeError(
            f"line {line}: to_toml に書けるのは文字列か数値か"
            "真偽値かリストか辞書だけです"
        )

    @staticmethod
    def _toml_string(text: str) -> str:
        # 🧾 JSON と同じ逃がし方で引用符に囲む（TOML の基本
        # 文字列でも同じ形が使える）。DEL は \u 形式に直す。
        return json.dumps(text, ensure_ascii=False).replace(
            "\x7f", "\\u007F"
        )

    @classmethod
    def _toml_key(cls, key: str) -> str:
        # 🧾 英数字・下線・ハイフンだけのキーはそのまま、それ
        # 以外は引用符で囲んで書く。
        if re.fullmatch(r"[A-Za-z0-9_-]+", key):
            return key
        return cls._toml_string(key)

    @classmethod
    def _toml_path(cls, path: list[str]) -> str:
        return ".".join(cls._toml_key(key) for key in path)

    def _csv_column(
        self, values: list[object], line: int
    ) -> list[str]:
        # 🧾 1 行目を見出しとして、指定した列の値を残りの行から
        # 順に取り出す。列は見出しの名前か 0 始まりの位置で
        # 書き、区切り文字は 3 つ目の引数で省略できる。
        delimiter = self._csv_delimiter(
            "csv_column", [values[0], *values[2:]], line
        )
        text = self._require_string(values[0], line, "csv_column")
        parsed = self._parse_csv_rows(text, line, delimiter)
        if not parsed:
            raise AslRuntimeError(
                f"line {line}: csv_column には見出しの行が"
                "必要です"
            )
        header = parsed[0][0]
        column = values[1]
        if isinstance(column, str):
            if column not in header:
                raise AslRuntimeError(
                    f"line {line}: csv_column の列 '{column}' は"
                    "見出しにありません"
                )
            index = header.index(column)
        elif _is_number(column) and not isinstance(column, bool) and (
            not isinstance(column, float) or column.is_integer()
        ):
            index = int(column)
            if not 0 <= index < len(header):
                raise AslRuntimeError(
                    f"line {line}: csv_column の列の位置は 0 から "
                    f"{len(header) - 1} までです"
                )
        else:
            raise AslRuntimeError(
                f"line {line}: csv_column の列は見出しの名前か"
                "0 始まりの位置で書いてください"
            )
        return [row[index] for row, _ in parsed[1:]]

    def _sort_csv(
        self, values: list[object], line: int
    ) -> str:
        # 🧾 1 行目を見出しとして、指定した列の文字列の
        # 文字コード順に残りの行を並び替える（安定な並び替えで、
        # 同じ値の行は元の順のまま）。列は見出しの名前か
        # 0 始まりの位置で書き、区切り文字は 3 つ目の引数で
        # 省略できる。
        delimiter = self._csv_delimiter(
            "sort_csv", [values[0], *values[2:]], line
        )
        text = self._require_string(values[0], line, "sort_csv")
        parsed = self._parse_csv_rows(text, line, delimiter)
        if not parsed:
            raise AslRuntimeError(
                f"line {line}: sort_csv には見出しの行が必要です"
            )
        header = parsed[0][0]
        column = values[1]
        if isinstance(column, str):
            if column not in header:
                raise AslRuntimeError(
                    f"line {line}: sort_csv の列 '{column}' は"
                    "見出しにありません"
                )
            index = header.index(column)
        elif _is_number(column) and not isinstance(column, bool) and (
            not isinstance(column, float) or column.is_integer()
        ):
            index = int(column)
            if not 0 <= index < len(header):
                raise AslRuntimeError(
                    f"line {line}: sort_csv の列の位置は 0 から "
                    f"{len(header) - 1} までです"
                )
        else:
            raise AslRuntimeError(
                f"line {line}: sort_csv の列は見出しの名前か"
                "0 始まりの位置で書いてください"
            )
        rows = [row for row, _ in parsed[1:]]
        rows.sort(key=lambda row: row[index])
        return self._csv_text([header, *rows], delimiter)

    def _json_depth(self, value: object, line: int) -> int:
        # 🧾 値の入れ子の深さ。数値・文字列・真偽値は 0、空の
        # リスト・辞書は 1、入れ子は中身の最大の深さに 1 を
        # 足す。JSON にできない値（None や有限でない数値、
        # 自分自身を含む値）は知らせる。
        self._check_json_value(value, line, for_write=True)
        return self._json_depth_inner(value, line)

    def _json_depth_inner(self, value: object, line: int) -> int:
        if isinstance(value, dict):
            if not value:
                return 1
            return 1 + max(
                self._json_depth_inner(item, line)
                for item in value.values()
            )
        if isinstance(value, list):
            if not value:
                return 1
            return 1 + max(
                self._json_depth_inner(item, line) for item in value
            )
        return 0
