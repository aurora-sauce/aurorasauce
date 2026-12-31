# 🗂️ JSON と CSV の読み書き
# Evaluator のミックスインとして使う。単体では使わない。
# メソッド本文は分割前の evaluator.py からそのまま移した。


import csv
import io
import json
import math

from ._evaluator_common import AslRuntimeError, _is_number


class _JsonCsvMixin:
    """🗂️ JSON と CSV の読み書き。Evaluator のミックスインとして使う。"""

    # 📌 JSON の読み書き（Phase 13）とデータ形式の拡充（Phase 41 / 52）
    def _json_builtin(
        self, name: str, values: list[object], line: int
    ) -> object:
        # 🧾 parse_json は JSON 文字列を値にし、to_json は値を
        # JSON 文字列にする。辞書・リスト・文字列・数値・真偽値は
        # そのまま行き来できる。言語に無い null（入れ子の中も）は
        # 黙って別の値にせず日本語エラーにする。NaN / Infinity の
        # ような JSON の形でない定数や、大きすぎる数値も同じ。
        # Phase 41 では検証（is_valid_json）・整形（format_json /
        # to_json_pretty）・圧縮（minify_json）と、1 行に 1 つの
        # JSON を並べる JSON Lines の読み書きを足した。整形・圧縮
        # も parse_json と同じ決まりで読み、null などは知らせる。
        # Phase 52 では JSON Lines の検証、キーを文字コード順に
        # 並び替えた整形、辞書の JSON のキー一覧を足した。
        if name in ("is_valid_json", "is_valid_json_lines"):
            text = self._require_string(values[0], line, name)
            try:
                if name == "is_valid_json":
                    self._parse_json_text(text, line)
                else:
                    self._parse_json_lines_text(text, line)
            except AslRuntimeError:
                return False
            return True
        if name in (
            "parse_json",
            "format_json",
            "minify_json",
            "sort_json",
            "json_keys",
        ):
            text = self._require_string(values[0], line, name)
            value = self._parse_json_text(text, line)
            if name == "parse_json":
                return value
            if name == "json_keys":
                if not isinstance(value, dict):
                    raise AslRuntimeError(
                        f"line {line}: json_keys に渡せるのは"
                        "辞書の JSON だけです"
                    )
                return list(value.keys())
            if name == "minify_json":
                return self._dump_json(value, line, compact=True)
            indent = self._json_indent(name, values, line)
            return self._dump_json(
                value,
                line,
                indent=indent,
                sort_keys=name == "sort_json",
            )
        if name == "parse_json_lines":
            text = self._require_string(values[0], line, name)
            return self._parse_json_lines_text(text, line)
        if name == "to_json_lines":
            items = self._require_list(values[0], line, name)
            lines = []
            for index, item in enumerate(items, start=1):
                try:
                    lines.append(self._dump_json(item, line))
                except AslRuntimeError as error:
                    raise AslRuntimeError(
                        f"{error}（{index} 番目の要素）"
                    ) from None
            return "".join(f"{text}\n" for text in lines)
        # 🧾 to_json は表示形式に近い形（キーは入れた順、日本語は
        # そのまま）で書く。文字列の中の引用符・改行などは JSON の
        # 決まりで逃がすので、parse_json でそのまま読み戻せる。
        # to_json_pretty は字下げして読みやすく書く（最後に改行は
        # 付けない）。to_json_sorted は入れ子の辞書も含め、キーを
        # 文字コード順に並び替えて字下げする。
        if name in ("to_json_pretty", "to_json_sorted"):
            indent = self._json_indent(name, values, line)
            return self._dump_json(
                values[0],
                line,
                indent=indent,
                sort_keys=name == "to_json_sorted",
            )
        return self._dump_json(values[0], line)

    def _parse_json_lines_text(
        self, text: str, line: int
    ) -> list[object]:
        # 🧾 1 行に 1 件の JSON を読み、空行は読み飛ばす。読めない
        # 行は JSON Lines の中の行番号を付けて知らせる。
        result: list[object] = []
        for number, row in enumerate(text.splitlines(), start=1):
            if not row.strip():
                continue
            try:
                result.append(self._parse_json_text(row, line))
            except AslRuntimeError as error:
                raise AslRuntimeError(
                    f"{error}（JSON Lines の {number} 行目）"
                ) from None
        return result

    def _parse_json_text(self, text: str, line: int) -> object:
        # 🧾 JSON 文字列を値にする。読めない形・大きすぎる数値・
        # 深すぎる入れ子・null は、行番号付きの日本語エラー。
        try:
            value = json.loads(text)
        except json.JSONDecodeError as error:
            raise AslRuntimeError(
                f"line {line}: JSON として読めません"
                f"（JSON の {error.lineno} 行目 "
                f"{error.colno} 列目付近）"
            ) from None
        except ValueError:
            # 🧾 桁数の上限を超える整数など。
            raise AslRuntimeError(
                f"line {line}: JSON の数値が大きすぎます"
            ) from None
        except RecursionError:
            raise AslRuntimeError(
                f"line {line}: JSON の入れ子が深すぎます"
            ) from None
        self._check_json_value(value, line)
        return value

    def _dump_json(
        self,
        value: object,
        line: int,
        *,
        indent: int | None = None,
        compact: bool = False,
        sort_keys: bool = False,
    ) -> str:
        # 🧾 値を JSON 文字列にする。キーは入れた順、日本語は
        # そのまま。compact は空白を除いた形、indent は字下げの
        # 幅（半角空白の数）。sort_keys のときだけ、入れ子の辞書も
        # 含めてキーを文字コード順に並び替える。
        self._check_json_value(value, line, for_write=True)
        try:
            if compact:
                return json.dumps(
                    value,
                    ensure_ascii=False,
                    separators=(",", ":"),
                    sort_keys=sort_keys,
                )
            return json.dumps(
                value,
                ensure_ascii=False,
                indent=indent,
                sort_keys=sort_keys,
            )
        except ValueError:
            # 🧾 桁数の上限を超える整数など。
            raise AslRuntimeError(
                f"line {line}: 数値が大きすぎて JSON にできません"
            ) from None
        except RecursionError:
            raise AslRuntimeError(
                f"line {line}: 入れ子が深すぎて JSON にできません"
            ) from None

    @staticmethod
    def _json_indent(
        name: str, values: list[object], line: int
    ) -> int:
        # 🧾 整形の字下げ幅は省略時 2 で、0 から 8 までの整数
        # （整数値の小数もよい。真偽値は数として扱わない）。
        if len(values) < 2:
            return 2
        width = values[1]
        if not _is_number(width) or (
            isinstance(width, float) and not width.is_integer()
        ):
            raise AslRuntimeError(
                f"line {line}: {name} の字下げの幅は"
                "整数で書いてください"
            )
        if not 0 <= int(width) <= 8:
            raise AslRuntimeError(
                f"line {line}: {name} の字下げの幅は"
                "0 から 8 までです"
            )
        return int(width)

    @classmethod
    def _check_json_value(
        cls, value: object, line: int, *, for_write: bool = False
    ) -> None:
        # 🧾 JSON と行き来できる値か確かめる。読む側では null と
        # 有限でない数値を弾き、書く側では自分自身を含む
        # リスト・辞書と有限でない数値を弾く（表示の [...] の
        # ような省略は、読み戻せなくなるのでしない）。
        cls._check_json_inner(value, line, for_write, set())

    @classmethod
    def _check_json_inner(
        cls,
        value: object,
        line: int,
        for_write: bool,
        seen: set[int],
    ) -> None:
        if value is None:
            raise AslRuntimeError(
                f"line {line}: JSON の null はこの言語の値に"
                "できません"
            )
        if isinstance(value, float) and not math.isfinite(value):
            if for_write:
                raise AslRuntimeError(
                    f"line {line}: 大きすぎる数値は JSON に"
                    "できません"
                )
            raise AslRuntimeError(
                f"line {line}: JSON として読めません"
                "（数値が大きすぎます）"
            )
        if isinstance(value, (list, dict)):
            if id(value) in seen:
                raise AslRuntimeError(
                    f"line {line}: 自分自身を含む値は JSON に"
                    "できません"
                )
            seen.add(id(value))
            try:
                items = (
                    value.values() if isinstance(value, dict) else value
                )
                for item in items:
                    cls._check_json_inner(item, line, for_write, seen)
            except RecursionError:
                raise AslRuntimeError(
                    f"line {line}: 入れ子が深すぎます"
                ) from None
            finally:
                seen.discard(id(value))

    # 📌 CSV の読み書き（Phase 26）とデータ形式の拡充（Phase 41 / 52）
    def _csv_builtin(
        self, name: str, values: list[object], line: int
    ) -> object:
        # 📊 parse_csv / to_csv は行（文字列などのリスト）の
        # リストと CSV 文字列を行き来し、parse_csv_records /
        # to_csv_records は 1 行目を見出しとして辞書のリストと
        # 行き来する。区切りは省略時カンマで、2 番目の引数で
        # 1 文字だけ指定できる（タブは書きにくいため "tab" と
        # 書く）。読んだ値は
        # 変換せずすべて文字列にする（数として使うときは number
        # で変換）。Phase 41 では検証（is_valid_csv）と見出しの
        # 取り出し（csv_header）も足した。Phase 52 では行数と
        # 列数を辞書で返す csv_shape も足した（見出し行も行数に
        # 数え、空の CSV はどちらも 0）。
        delimiter = self._csv_delimiter(name, values, line)
        if name in (
            "parse_csv",
            "parse_csv_records",
            "is_valid_csv",
            "csv_header",
            "csv_shape",
        ):
            text = values[0]
            if not isinstance(text, str):
                raise AslRuntimeError(
                    f"line {line}: {name} に渡せるのは文字列だけです"
                )
            if name == "is_valid_csv":
                try:
                    self._parse_csv_rows(text, line, delimiter)
                except AslRuntimeError:
                    return False
                return True
            rows = self._parse_csv_rows(text, line, delimiter)
            if name == "parse_csv":
                return [row for row, _ in rows]
            if name == "csv_header":
                return list(rows[0][0]) if rows else []
            if name == "csv_shape":
                return {
                    "rows": len(rows),
                    "columns": len(rows[0][0]) if rows else 0,
                }
            return self._csv_records(rows, line)
        if name == "to_csv":
            rows = self._require_list(values[0], line, name)
            return self._to_csv_text(rows, line, name, delimiter)
        records = self._require_list(values[0], line, name)
        return self._to_csv_records_text(
            records, line, name, delimiter
        )

    @staticmethod
    def _csv_delimiter(
        name: str, values: list[object], line: int
    ) -> str:
        # 📊 区切り文字は省略時カンマ。指定する場合は 1 文字で、
        # 引用符・改行・BOM・書けない文字は区切りにできない
        # （読み書きの決まりとぶつかるため）。
        if len(values) < 2:
            return ","
        delimiter = values[1]
        if delimiter == "tab":
            return "\t"
        if not isinstance(delimiter, str) or len(delimiter) != 1:
            raise AslRuntimeError(
                f"line {line}: {name} の区切り文字は"
                '1 文字の文字列か "tab" で書いてください'
            )
        if delimiter in '"\r\n\ufeff\x00':
            raise AslRuntimeError(
                f"line {line}: {name} の区切り文字に"
                "その文字は使えません"
            )
        return delimiter

    @staticmethod
    def _parse_csv_rows(
        text: str, line: int, delimiter: str = ","
    ) -> list[tuple[list[str], int]]:
        # 📊 先頭の BOM（表計算ソフトが付ける目印）は読み飛ばす。
        # 改行は LF / CRLF / CR のどれでも行の区切りにし、引用符で
        # 囲んだ中のカンマ・引用符（2 つ重ね）・改行は値の一部と
        # して読む。空行は読み飛ばし（空の値 1 つだけの行は
        # "" と書く）、列数が最初の行と違う行は書き間違いとして
        # CSV の中の行番号付きで知らせる。
        if text.startswith("\ufeff"):
            text = text[1:]
        reader = csv.reader(
            io.StringIO(text, newline=""),
            delimiter=delimiter,
            strict=True,
        )
        rows: list[tuple[list[str], int]] = []
        try:
            for row in reader:
                if not row:
                    continue
                if rows and len(row) != len(rows[0][0]):
                    raise AslRuntimeError(
                        f"line {line}: CSV として読めません"
                        f"（CSV の {reader.line_num} 行目は "
                        f"{len(row)} 列ですが、最初の行は "
                        f"{len(rows[0][0])} 列です）"
                    )
                rows.append((row, reader.line_num))
        except csv.Error:
            raise AslRuntimeError(
                f"line {line}: CSV として読めません"
                f"（CSV の {max(reader.line_num, 1)} 行目付近）"
            ) from None
        return rows

    @staticmethod
    def _csv_records(
        rows: list[tuple[list[str], int]],
        line: int,
        label: str = "CSV",
    ) -> list[dict[str, str]]:
        # 📊 1 行目を見出しとして、残りの行を辞書にする。見出しが
        # 空・重なっていると辞書で表せないため日本語エラーにする。
        # 見出しだけ・空の CSV は空のリストを返す。Markdown 表の
        # 変換でも同じ決まりを使い、呼び名だけを変える。
        if not rows:
            return []
        header, header_line = rows[0]
        seen: set[str] = set()
        for key in header:
            if not key:
                raise AslRuntimeError(
                    f"line {line}: {label} の見出しは空にできません"
                    f"（{label} の {header_line} 行目）"
                )
            if key in seen:
                raise AslRuntimeError(
                    f"line {line}: {label} の見出し '{key}' が"
                    f"重なっています（{label} の {header_line} 行目）"
                )
            seen.add(key)
        return [
            dict(zip(header, row, strict=True)) for row, _ in rows[1:]
        ]

    def _to_csv_text(
        self,
        rows: list[object],
        line: int,
        name: str,
        delimiter: str = ",",
    ) -> str:
        # 📊 行のリストを CSV 文字列にする。各行はリストで、列数は
        # 最初の行にそろえる。空のリストは空の文字列を返す。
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
                    self._csv_field(value, line, name, index, column)
                    for column, value in enumerate(row, start=1)
                ]
            )
        return self._csv_text(fields, delimiter)

    def _to_csv_records_text(
        self,
        records: list[object],
        line: int,
        name: str,
        delimiter: str = ",",
    ) -> str:
        # 📊 辞書のリストを、見出し行付きの CSV 文字列にする。
        # 見出しはキーが最初に現れた順に集め、無いキーの場所は
        # 空の値にする。空のリストは空の文字列を返す。
        if not records:
            return ""
        header: list[str] = []
        for index, record in enumerate(records, start=1):
            if not isinstance(record, dict):
                raise AslRuntimeError(
                    f"line {line}: {name} の {index} 件目は"
                    "辞書で書いてください"
                )
            for key in record:
                if not key:
                    raise AslRuntimeError(
                        f"line {line}: {name} の見出しになるキーは"
                        "空にできません"
                    )
                if key not in header:
                    header.append(key)
        if not header:
            raise AslRuntimeError(
                f"line {line}: {name} には見出しになるキーが"
                "ありません"
            )
        fields = [header]
        for index, record in enumerate(records, start=1):
            assert isinstance(record, dict)
            fields.append(
                [
                    self._csv_field(
                        record.get(key, ""), line, name, index, column
                    )
                    for column, key in enumerate(header, start=1)
                ]
            )
        return self._csv_text(fields, delimiter)

    @staticmethod
    def _csv_field(
        value: object, line: int, name: str, row: int, column: int
    ) -> str:
        # 📊 CSV の値にできるのは文字列・数値・真偽値だけ。真偽値は
        # true / false、数値は表示形式で書く。リスト・辞書や
        # 有限でない数値は、読み戻せなくなるため日本語エラー。
        if isinstance(value, str):
            text = value
        elif isinstance(value, bool):
            text = "true" if value else "false"
        elif _is_number(value):
            if isinstance(value, float) and not math.isfinite(value):
                raise AslRuntimeError(
                    f"line {line}: {name} の {row} 行目 {column} 列目の"
                    "数値が大きすぎて CSV にできません"
                )
            try:
                text = str(value)
            except ValueError:
                # 📊 桁数の上限を超える整数など。
                raise AslRuntimeError(
                    f"line {line}: {name} の {row} 行目 {column} 列目の"
                    "数値が大きすぎて CSV にできません"
                ) from None
        else:
            raise AslRuntimeError(
                f"line {line}: {name} の {row} 行目 {column} 列目に"
                "書けるのは文字列か数値か真偽値だけです"
            )
        if "\x00" in text:
            raise AslRuntimeError(
                f"line {line}: {name} の {row} 行目 {column} 列目に"
                "書けない文字が含まれています"
            )
        return text

    @staticmethod
    def _csv_text(
        fields: list[list[str]], delimiter: str = ","
    ) -> str:
        # 📊 区切り文字・引用符・改行を含む値と、前後に空白の
        # ある値は引用符で囲み、中の引用符は 2 つ重ねる。行の
        # 区切りは LF で、最後の行にも付ける（空のリストは空の
        # 文字列）。
        lines = []
        for row in fields:
            cells = []
            for field in row:
                if (
                    field != field.strip()
                    or any(
                        char in field
                        for char in delimiter + '"\r\n'
                    )
                    or field.startswith("\ufeff")
                    or (len(row) == 1 and not field)
                ):
                    cells.append('"' + field.replace('"', '""') + '"')
                else:
                    cells.append(field)
            lines.append(delimiter.join(cells))
        return "".join(f"{text}\n" for text in lines)
