# 📁 ファイルとパスの組み込み（後半）
# Evaluator のミックスインとして使う。単体では使わない。
# メソッド本文は分割前の evaluator.py からそのまま移した。


import os
from pathlib import Path

from ._evaluator_common import AslRuntimeError, _path_suffix


class _FileExpansionMixin:
    """📁 ファイルとパスの組み込み（後半）。Evaluator のミックスインとして使う。"""

    # 📁 拡張子の形の確認（Phase 73）。点付きでもよく、区切りや
    # 点や空白や空の拡張子は受け付けない（has_extension と
    # 同じ決まり）。点なしの拡張子を返す。
    @staticmethod
    def _require_extension(
        value: object, line: int, name: str
    ) -> str:
        if not isinstance(value, str):
            raise AslRuntimeError(
                f"line {line}: {name} の拡張子は"
                "文字列で書いてください"
            )
        extension = value.removeprefix(".")
        if (
            not extension
            or extension != extension.strip()
            or any(mark in extension for mark in './\\\x00')
        ):
            raise AslRuntimeError(
                f"line {line}: {name} の拡張子に"
                "区切りや点や空白は入れられません"
            )
        return extension

    # 📁 名前の検証とパス文字列の変換（Phase 73）。実在は
    # 確かめない。is_valid_file_name は区切りを含まない 1 つの
    # 名前として使えるかで、使えない文字・末尾の点や空白・
    # 予約名は false、文字列でない引数はエラーにする。
    # expand_home_path は先頭の "~" だけをホームフォルダへ
    # 広げ、"~名前" の形は受け付けない。
    def _path_expansion5(
        self, name: str, values: list[object], line: int
    ) -> object:
        if name == "is_valid_file_name":
            value = values[0]
            if not isinstance(value, str):
                raise AslRuntimeError(
                    f"line {line}: is_valid_file_name の名前は"
                    "文字列で書いてください"
                )
            if (
                not value.strip()
                or value in (".", "..")
                or value != value.strip()
                or value.endswith(".")
                or any(
                    mark in value for mark in '/\\<>:"|?*\x00'
                )
                or any(ord(mark) < 32 for mark in value)
            ):
                return False
            stem = value.split(".", 1)[0].upper()
            reserved = {"CON", "PRN", "AUX", "NUL"} | {
                f"{prefix}{number}"
                for prefix in ("COM", "LPT")
                for number in range(1, 10)
            }
            return stem not in reserved
        target_text = self._require_path(values[0], line, name)
        target = Path(target_text)
        if name == "expand_home_path":
            if target_text == "~" or target_text.startswith(
                ("~/", "~\\")
            ):
                try:
                    home = Path.home()
                except (OSError, RuntimeError) as error:
                    raise AslRuntimeError(
                        f"line {line}: ホームフォルダを"
                        f"確かめられません ({error})"
                    ) from None
                if target_text == "~":
                    return str(home)
                return str(Path(home, target_text[2:]))
            if target_text.startswith("~"):
                raise AslRuntimeError(
                    f"line {line}: expand_home_path は先頭の"
                    "「~」だけを広げられます"
                    "（「~名前」の形は書けません）"
                )
            return target_text
        if not target.name or target.name in (".", ".."):
            raise AslRuntimeError(
                f"line {line}: {name} のパスには名前が必要です"
            )
        parent = str(target.parent)
        if name == "ensure_extension":
            extension = self._require_extension(values[1], line, name)
            if _path_suffix(target) == f".{extension}":
                return target_text
            base = target_text
            if target.name.endswith("."):
                base = target_text[:-1]
            return f"{base}.{extension}"
        if name == "remove_extension":
            stem = target.stem
            if (
                not _path_suffix(target)
                and target.name.endswith(".")
                and target.name not in (".", "..")
            ):
                stem = target.name[:-1]
            return (
                stem
                if parent == "."
                else str(Path(parent, stem))
            )
        # 📁 with_path_stem は拡張子を保ったまま名前の本体だけを
        # 付け替える。末尾の点だけの名前は点を残す。
        stem_text = values[1]
        if not isinstance(stem_text, str):
            raise AslRuntimeError(
                f"line {line}: with_path_stem の名前は"
                "文字列で書いてください"
            )
        if (
            not stem_text.strip()
            or stem_text in (".", "..")
            or stem_text != stem_text.strip()
            or stem_text.endswith(".")
            or any(mark in stem_text for mark in '/\\\x00')
        ):
            raise AslRuntimeError(
                f"line {line}: with_path_stem の名前に"
                "区切りは入れられません"
            )
        suffix = _path_suffix(target)
        if (
            not suffix
            and target.name.endswith(".")
            and target.name not in (".", "..")
        ):
            suffix = "."
        new_name = f"{stem_text}{suffix}"
        return (
            new_name
            if parent == "."
            else str(Path(parent, new_name))
        )

    # 📁 拡張子別の一覧と直下の件数（Phase 73）。一覧は直下の
    # 通常ファイルだけを文字コード順に返し、リンクは入れない
    # （list_regular_files と同じ流儀）。拡張子の大文字・
    # 小文字は区別する。count_entries はリンクや隠しものも
    # 含めた直下の全部を数える。
    def _file_expansion5(
        self,
        name: str,
        values: list[object],
        path: Path,
        path_text: str,
        line: int,
    ) -> object:
        if not path.is_dir():
            if path.is_symlink() or path.exists():
                raise AslRuntimeError(
                    f"line {line}: フォルダではありません: {path_text}"
                )
            raise AslRuntimeError(
                f"line {line}: フォルダが見つかりません: {path_text}"
            )
        try:
            entries = list(path.iterdir())
        except OSError as error:
            raise AslRuntimeError(
                f"line {line}: フォルダの一覧を読めません: "
                f"{path_text} ({error})"
            ) from None
        if name == "count_entries":
            return len(entries)
        extension = self._require_extension(values[1], line, name)
        return sorted(
            entry.name
            for entry in entries
            if entry.is_file()
            and not entry.is_symlink()
            and _path_suffix(entry) == f".{extension}"
        )

    # 📁 名前の安全化とパス文字列の変換（Phase 84）。
    # sanitize_file_name は使えない文字を "_" に置き換え、
    # 前後の空白と末尾の点を取り除く。空や "." / ".." は
    # "_"、予約名は本体の末尾に "_" を付ける。contract_home_path は
    # ホームフォルダ自身とその中だけを "~" の形に短くし、
    # 相対パスとホームの外はそのまま返す（リンク先は解決
    # しない）。拡張子の大小変換は最後の拡張子だけを変える。
    # unique_path は実在（壊れたリンクを含む）と重ならない
    # 名前を "-1"、"-2" の順に探す。is_same_entry はリンク先
    # までたどって同じ実体かで、無いものや壊れたリンクは
    # false にする。
    def _path_expansion6(
        self, name: str, values: list[object], line: int
    ) -> object:
        if name == "sanitize_file_name":
            value = values[0]
            if not isinstance(value, str):
                raise AslRuntimeError(
                    f"line {line}: sanitize_file_name の名前は"
                    "文字列で書いてください"
                )
            cleaned = "".join(
                "_"
                if mark in '/\\<>:"|?*' or ord(mark) < 32
                else mark
                for mark in value
            ).strip()
            cleaned = cleaned.rstrip(". ").strip()
            if cleaned in ("", ".", ".."):
                return "_"
            stem = cleaned.split(".", 1)[0].upper()
            reserved = {"CON", "PRN", "AUX", "NUL"} | {
                f"{prefix}{number}"
                for prefix in ("COM", "LPT")
                for number in range(1, 10)
            }
            if stem in reserved:
                head, dot, rest = cleaned.partition(".")
                cleaned = f"{head}_{dot}{rest}"
            return cleaned
        target_text = self._require_path(values[0], line, name)
        target = Path(target_text)
        if name == "is_same_entry":
            other_text = self._require_path(values[1], line, name)
            try:
                return os.path.samefile(target, Path(other_text))
            except OSError:
                return False
        if name == "contract_home_path":
            if not target.is_absolute():
                return target_text
            normalized = Path(os.path.normpath(target_text))
            try:
                home = Path(os.path.normpath(str(Path.home())))
            except (OSError, RuntimeError) as error:
                raise AslRuntimeError(
                    f"line {line}: ホームフォルダを"
                    f"確かめられません ({error})"
                ) from None
            if normalized == home:
                return "~"
            try:
                relative = normalized.relative_to(home)
            except ValueError:
                return target_text
            return str(Path("~", relative))
        if not target.name or target.name in (".", ".."):
            raise AslRuntimeError(
                f"line {line}: {name} のパスには名前が必要です"
            )
        parent = str(target.parent)
        if name in ("lower_path_extension", "upper_path_extension"):
            if not _path_suffix(target):
                return target_text
            suffix = (
                _path_suffix(target).lower()
                if name == "lower_path_extension"
                else _path_suffix(target).upper()
            )
            new_name = f"{target.stem}{suffix}"
            return (
                new_name
                if parent == "."
                else str(Path(parent, new_name))
            )
        # 📁 unique_path は重ならない名前を探すだけで、作らない。
        if not target.is_symlink() and not target.exists():
            return target_text
        stem = target.stem
        suffix = _path_suffix(target)
        if (
            not suffix
            and target.name.endswith(".")
            and target.name not in (".", "..")
        ):
            stem = target.name[:-1]
            suffix = "."
        number = 1
        while True:
            candidate_name = f"{stem}-{number}{suffix}"
            candidate = (
                Path(candidate_name)
                if parent == "."
                else Path(parent, candidate_name)
            )
            if not candidate.is_symlink() and not candidate.exists():
                return str(candidate)
            number += 1

    # 📁 隠しものとリンクの一覧、種類別・拡張子別の件数
    # （Phase 84）。直下だけを見て、名前は文字コード順に返す。
    # count_files / count_folders / extension_counts はリンクを
    # 数えず、通常ファイル・フォルダだけを対象にする。
    # extension_counts のキーは点なしの拡張子で、大文字・
    # 小文字は区別し、拡張子が無いものは空の文字列に数える。
    def _file_expansion6(
        self, name: str, path: Path, path_text: str, line: int
    ) -> object:
        if not path.is_dir():
            if path.is_symlink() or path.exists():
                raise AslRuntimeError(
                    f"line {line}: フォルダではありません: {path_text}"
                )
            raise AslRuntimeError(
                f"line {line}: フォルダが見つかりません: {path_text}"
            )
        try:
            entries = list(path.iterdir())
        except OSError as error:
            raise AslRuntimeError(
                f"line {line}: フォルダの一覧を読めません: "
                f"{path_text} ({error})"
            ) from None
        if name == "list_hidden_entries":
            return sorted(
                entry.name
                for entry in entries
                if entry.name.startswith(".")
            )
        if name == "list_symlinks":
            return sorted(
                entry.name for entry in entries if entry.is_symlink()
            )
        if name == "count_files":
            return sum(
                1
                for entry in entries
                if entry.is_file() and not entry.is_symlink()
            )
        if name == "count_folders":
            return sum(
                1
                for entry in entries
                if entry.is_dir() and not entry.is_symlink()
            )
        counts: dict[str, int] = {}
        for entry in entries:
            if entry.is_file() and not entry.is_symlink():
                extension = _path_suffix(entry).removeprefix(".")
                counts[extension] = counts.get(extension, 0) + 1
        return {key: counts[key] for key in sorted(counts)}

    # 📁 拡張子・置き場所の一致と部分の編集（Phase 95）。
    # 実在は確かめず、"." や ".." を字面のまま整理してから
    # 比べる・編集する（リンク先や大文字・小文字の同一視は
    # しない）。部分の位置はルートを除く 0 始まりで、差し込む
    # 部分は区切りを含まない 1 つの名前だけを受け付ける。
    # parent_path は整理後の親で、名前だけのパスや "." は
    # "."、ルートはルートそのものを返す。
    def _path_expansion7(
        self, name: str, values: list[object], line: int
    ) -> object:
        target_text = self._require_path(values[0], line, name)
        target = Path(target_text)
        normalized = os.path.normpath(target_text)
        normalized_path = Path(normalized)
        if name in ("has_same_extension", "has_same_folder"):
            other_text = self._require_path(values[1], line, name)
            other = Path(other_text)
            if name == "has_same_extension":
                return _path_suffix(target) == _path_suffix(other)
            if target.is_absolute() != other.is_absolute():
                return False
            other_normalized = Path(os.path.normpath(other_text))
            return str(normalized_path.parent) == str(
                other_normalized.parent
            )
        if name == "parent_path":
            if normalized == ".":
                return "."
            return str(normalized_path.parent)
        parts = [
            part
            for part in normalized_path.parts
            if part != normalized_path.anchor
        ]
        if normalized == ".":
            parts = []
        position = self._require_integer(
            values[1], line, name, "位置"
        )
        limit = len(parts) if name == "insert_path_part" else len(parts) - 1
        if position < 0 or position > limit:
            if limit < 0:
                raise AslRuntimeError(
                    f"line {line}: {name} のパスには"
                    "取り除ける部分がありません"
                )
            raise AslRuntimeError(
                f"line {line}: {name} の位置が範囲外です"
                f"（0 から {limit} までです）"
            )
        if name == "remove_path_part":
            del parts[position]
        else:
            part = values[2]
            if not isinstance(part, str):
                raise AslRuntimeError(
                    f"line {line}: {name} の部分は"
                    "文字列で書いてください"
                )
            if (
                not part.strip()
                or part in (".", "..")
                or part != part.strip()
                or any(mark in part for mark in '/\\\x00')
            ):
                raise AslRuntimeError(
                    f"line {line}: {name} の部分に"
                    "区切りは入れられません"
                )
            if name == "insert_path_part":
                parts.insert(position, part)
            else:
                parts[position] = part
        if normalized_path.anchor:
            return str(Path(normalized_path.anchor, *parts))
        return str(Path(*parts)) if parts else "."

    # 📁 通常のファイル・フォルダの判定、ファイル同士の比較、
    # 隠しものとリンクの件数、直下の大きさの合計（Phase 95）。
    # is_regular_file / is_regular_folder はリンクを数えず、
    # 無いものや種類の違うものは false にする。比較はリンク先
    # のファイル同士で比べ、無いものやフォルダはエラーにする。
    # total_file_size は直下の通常ファイルだけの合計で、隠し
    # ファイルも含み、リンクと入れ子は数えない。
    def _file_expansion7(
        self,
        name: str,
        values: list[object],
        path: Path,
        path_text: str,
        line: int,
    ) -> object:
        if name == "is_regular_file":
            try:
                return path.is_file() and not path.is_symlink()
            except OSError:
                return False
        if name == "is_regular_folder":
            try:
                return path.is_dir() and not path.is_symlink()
            except OSError:
                return False
        if name in ("is_newer_file", "is_larger_file"):
            other_text = self._require_path(values[1], line, name)
            other = Path(other_text)
            for target, target_text in (
                (path, path_text),
                (other, other_text),
            ):
                if target.is_dir():
                    raise AslRuntimeError(
                        f"line {line}: ファイルではありません"
                        f"（フォルダです）: {target_text}"
                    )
                if not target.is_file():
                    raise AslRuntimeError(
                        f"line {line}: ファイルが見つかりません: "
                        f"{target_text}"
                    )
            try:
                if name == "is_newer_file":
                    return path.stat().st_mtime > other.stat().st_mtime
                return path.stat().st_size > other.stat().st_size
            except OSError as error:
                raise AslRuntimeError(
                    f"line {line}: ファイルの情報を読めません: "
                    f"{path_text} ({error})"
                ) from None
        if not path.is_dir():
            if path.is_symlink() or path.exists():
                raise AslRuntimeError(
                    f"line {line}: フォルダではありません: {path_text}"
                )
            raise AslRuntimeError(
                f"line {line}: フォルダが見つかりません: {path_text}"
            )
        try:
            entries = list(path.iterdir())
        except OSError as error:
            raise AslRuntimeError(
                f"line {line}: フォルダの一覧を読めません: "
                f"{path_text} ({error})"
            ) from None
        if name == "count_hidden_entries":
            return sum(
                1 for entry in entries if entry.name.startswith(".")
            )
        if name == "count_symlinks":
            return sum(1 for entry in entries if entry.is_symlink())
        total = 0
        try:
            for entry in entries:
                if entry.is_file() and not entry.is_symlink():
                    total += entry.stat().st_size
        except OSError as error:
            raise AslRuntimeError(
                f"line {line}: ファイルの情報を読めません: "
                f"{path_text} ({error})"
            ) from None
        return total

    # 📁 名前の一致・祖先関係と部分の取り出し・編集（Phase 106）。
    # 実在は確かめず、"." や ".." を字面のまま整理してから
    # 比べる・編集する（リンク先や大文字・小文字の同一視は
    # しない）。部分の位置はルートを除く 0 始まり。祖先関係は
    # 自分自身を含まず、絶対パスと相対パスは祖先にならない。
    def _path_expansion8(
        self, name: str, values: list[object], line: int
    ) -> object:
        target_text = self._require_path(values[0], line, name)
        normalized = os.path.normpath(target_text)
        normalized_path = Path(normalized)
        parts = [
            part
            for part in normalized_path.parts
            if part != normalized_path.anchor
        ]
        if normalized == ".":
            parts = []

        def rebuild(new_parts: list[str]) -> str:
            if normalized_path.anchor:
                return str(Path(normalized_path.anchor, *new_parts))
            return str(Path(*new_parts)) if new_parts else "."

        if name in ("has_same_name", "is_path_ancestor"):
            other_text = self._require_path(values[1], line, name)
            other_normalized = os.path.normpath(other_text)
            other_path = Path(other_normalized)
            if name == "has_same_name":
                return normalized_path.name == other_path.name
            if normalized_path.is_absolute() != other_path.is_absolute():
                return False
            if normalized_path.anchor != other_path.anchor:
                return False
            other_parts = [
                part
                for part in other_path.parts
                if part != other_path.anchor
            ]
            if other_normalized == ".":
                other_parts = []
            return (
                len(parts) < len(other_parts)
                and other_parts[: len(parts)] == parts
            )
        if name == "reverse_path_parts":
            return rebuild(list(reversed(parts)))
        if name in ("drop_first_path_part", "drop_last_path_part"):
            if not parts:
                raise AslRuntimeError(
                    f"line {line}: {name} のパスには"
                    "取り除ける部分がありません"
                )
            return rebuild(
                parts[1:] if name == "drop_first_path_part" else parts[:-1]
            )
        if name == "path_part":
            position = self._require_integer(
                values[1], line, name, "位置"
            )
            if position < 0 or position >= len(parts):
                if not parts:
                    raise AslRuntimeError(
                        f"line {line}: {name} のパスには"
                        "取り出せる部分がありません"
                    )
                raise AslRuntimeError(
                    f"line {line}: {name} の位置が範囲外です"
                    f"（0 から {len(parts) - 1} までです）"
                )
            return parts[position]
        count = self._require_integer(values[1], line, name, "個数")
        if count < 0 or count > len(parts):
            raise AslRuntimeError(
                f"line {line}: {name} の個数が範囲外です"
                f"（0 から {len(parts)} までです）"
            )
        return rebuild(parts[:count])

    # 📁 古い・小さいファイルかの比較、空ファイルの一覧と件数、
    # 直下の大きさの平均と拡張子別の合計（Phase 106）。比較は
    # リンク先のファイル同士で比べ、無いものやフォルダは
    # エラーにする。集計は直下の通常ファイルだけが対象で、
    # 隠しファイルも含み、リンクと入れ子は数えない。
    def _file_expansion8(
        self,
        name: str,
        values: list[object],
        path: Path,
        path_text: str,
        line: int,
    ) -> object:
        if name in ("is_older_file", "is_smaller_file"):
            other_text = self._require_path(values[1], line, name)
            other = Path(other_text)
            for target, target_text in (
                (path, path_text),
                (other, other_text),
            ):
                if target.is_dir():
                    raise AslRuntimeError(
                        f"line {line}: ファイルではありません"
                        f"（フォルダです）: {target_text}"
                    )
                if not target.is_file():
                    raise AslRuntimeError(
                        f"line {line}: ファイルが見つかりません: "
                        f"{target_text}"
                    )
            try:
                if name == "is_older_file":
                    return path.stat().st_mtime < other.stat().st_mtime
                return path.stat().st_size < other.stat().st_size
            except OSError as error:
                raise AslRuntimeError(
                    f"line {line}: ファイルの情報を読めません: "
                    f"{path_text} ({error})"
                ) from None
        if not path.is_dir():
            if path.is_symlink() or path.exists():
                raise AslRuntimeError(
                    f"line {line}: フォルダではありません: {path_text}"
                )
            raise AslRuntimeError(
                f"line {line}: フォルダが見つかりません: {path_text}"
            )
        try:
            entries = list(path.iterdir())
        except OSError as error:
            raise AslRuntimeError(
                f"line {line}: フォルダの一覧を読めません: "
                f"{path_text} ({error})"
            ) from None
        try:
            files = [
                (entry, entry.stat().st_size)
                for entry in entries
                if entry.is_file() and not entry.is_symlink()
            ]
        except OSError as error:
            raise AslRuntimeError(
                f"line {line}: ファイルの情報を読めません: "
                f"{path_text} ({error})"
            ) from None
        if name == "list_empty_files":
            return sorted(
                entry.name for entry, size in files if size == 0
            )
        if name == "count_empty_files":
            return sum(1 for _entry, size in files if size == 0)
        if name == "average_file_size":
            if not files:
                return 0
            return sum(size for _entry, size in files) / len(files)
        totals: dict[str, int] = {}
        for entry, size in files:
            extension = _path_suffix(entry).removeprefix(".")
            totals[extension] = totals.get(extension, 0) + size
        return {key: totals[key] for key in sorted(totals)}

    # 📁 名前の芯の一致・子孫関係と部分の抽出・編集（Phase 117）。
    # 実在は確かめず、"." や ".." を字面のまま整理してから
    # 比べる・編集する（リンク先や大文字・小文字の同一視は
    # しない）。部分の位置はルートを除く 0 始まり。子孫関係は
    # 自分自身を含まず、絶対パスと相対パスは子孫にならない。
    def _path_expansion9(
        self, name: str, values: list[object], line: int
    ) -> object:
        target_text = self._require_path(values[0], line, name)
        normalized = os.path.normpath(target_text)
        normalized_path = Path(normalized)
        parts = [
            part
            for part in normalized_path.parts
            if part != normalized_path.anchor
        ]
        if normalized == ".":
            parts = []

        def rebuild(new_parts: list[str]) -> str:
            if normalized_path.anchor:
                return str(Path(normalized_path.anchor, *new_parts))
            return str(Path(*new_parts)) if new_parts else "."

        if name in ("has_same_stem", "is_path_descendant"):
            other_text = self._require_path(values[1], line, name)
            other_normalized = os.path.normpath(other_text)
            other_path = Path(other_normalized)
            if name == "has_same_stem":

                def stem_of(path: Path) -> str:
                    if not path.name:
                        return ""
                    if (
                        not _path_suffix(path)
                        and path.name.endswith(".")
                        and path.name not in (".", "..")
                    ):
                        return path.name[:-1]
                    return path.stem

                return stem_of(normalized_path) == stem_of(other_path)
            if normalized_path.is_absolute() != other_path.is_absolute():
                return False
            if normalized_path.anchor != other_path.anchor:
                return False
            other_parts = [
                part
                for part in other_path.parts
                if part != other_path.anchor
            ]
            if other_normalized == ".":
                other_parts = []
            return (
                len(other_parts) < len(parts)
                and parts[: len(other_parts)] == other_parts
            )
        if name in (
            "take_last_path_parts",
            "drop_path_parts",
            "drop_last_path_parts",
        ):
            count = self._require_integer(values[1], line, name, "個数")
            if count < 0 or count > len(parts):
                raise AslRuntimeError(
                    f"line {line}: {name} の個数が範囲外です"
                    f"（0 から {len(parts)} までです）"
                )
            if name == "take_last_path_parts":
                return rebuild(parts[len(parts) - count :])
            if name == "drop_path_parts":
                return rebuild(parts[count:])
            return rebuild(parts[: len(parts) - count])
        if name == "slice_path_parts":
            start = self._require_integer(
                values[1], line, name, "開始位置"
            )
            end = self._require_integer(values[2], line, name, "終了位置")
            if start < 0 or end < start or end > len(parts):
                raise AslRuntimeError(
                    f"line {line}: {name} の位置が範囲外です"
                    f"（0 から {len(parts)} までで、開始位置は"
                    "終了位置以下です）"
                )
            return rebuild(parts[start:end])
        positions = [
            self._require_integer(values[1], line, name, "位置"),
            self._require_integer(values[2], line, name, "位置"),
        ]
        for position in positions:
            if position < 0 or position >= len(parts):
                if not parts:
                    raise AslRuntimeError(
                        f"line {line}: {name} のパスには"
                        "取り出せる部分がありません"
                    )
                raise AslRuntimeError(
                    f"line {line}: {name} の位置が範囲外です"
                    f"（0 から {len(parts) - 1} までです）"
                )
        moved = list(parts)
        if name == "move_path_part":
            # 📁 移動先は移した後の位置（move_element と同じ流儀）。
            part = moved.pop(positions[0])
            moved.insert(positions[1], part)
        else:
            moved[positions[0]], moved[positions[1]] = (
                moved[positions[1]],
                moved[positions[0]],
            )
        return rebuild(moved)

    # 📁 大きさと更新日時の一致の比較、空でないファイルの一覧と
    # 件数、直下の大きさの中央値（Phase 117）。比較はリンク先の
    # ファイル同士で比べ、無いものやフォルダはエラーにする。
    # 集計は直下の通常ファイルだけが対象で、隠しファイルも含み、
    # リンクと入れ子は数えない。中央値は偶数個なら真ん中の
    # 2 つの平均で、ファイルが無ければ 0。
    def _file_expansion9(
        self,
        name: str,
        values: list[object],
        path: Path,
        path_text: str,
        line: int,
    ) -> object:
        if name in ("is_same_size_file", "is_same_age_file"):
            other_text = self._require_path(values[1], line, name)
            other = Path(other_text)
            for target, target_text in (
                (path, path_text),
                (other, other_text),
            ):
                if target.is_dir():
                    raise AslRuntimeError(
                        f"line {line}: ファイルではありません"
                        f"（フォルダです）: {target_text}"
                    )
                if not target.is_file():
                    raise AslRuntimeError(
                        f"line {line}: ファイルが見つかりません: "
                        f"{target_text}"
                    )
            try:
                if name == "is_same_size_file":
                    return path.stat().st_size == other.stat().st_size
                return path.stat().st_mtime == other.stat().st_mtime
            except OSError as error:
                raise AslRuntimeError(
                    f"line {line}: ファイルの情報を読めません: "
                    f"{path_text} ({error})"
                ) from None
        if not path.is_dir():
            if path.is_symlink() or path.exists():
                raise AslRuntimeError(
                    f"line {line}: フォルダではありません: {path_text}"
                )
            raise AslRuntimeError(
                f"line {line}: フォルダが見つかりません: {path_text}"
            )
        try:
            entries = list(path.iterdir())
        except OSError as error:
            raise AslRuntimeError(
                f"line {line}: フォルダの一覧を読めません: "
                f"{path_text} ({error})"
            ) from None
        try:
            files = [
                (entry, entry.stat().st_size)
                for entry in entries
                if entry.is_file() and not entry.is_symlink()
            ]
        except OSError as error:
            raise AslRuntimeError(
                f"line {line}: ファイルの情報を読めません: "
                f"{path_text} ({error})"
            ) from None
        if name == "list_nonempty_files":
            return sorted(
                entry.name for entry, size in files if size > 0
            )
        if name == "count_nonempty_files":
            return sum(1 for _entry, size in files if size > 0)
        if not files:
            return 0
        sizes = sorted(size for _entry, size in files)
        middle = len(sizes) // 2
        if len(sizes) % 2:
            return sizes[middle]
        return (sizes[middle - 1] + sizes[middle]) / 2

    # 📁 直下の子・直接の親・深さの一致の判定と、部分の抽出・
    # 複製・回転・並び替え・重複取り除き（Phase 128）。実在は
    # 確かめず、"." や ".." を字面のまま整理してから比べる・
    # 編集する（大文字・小文字は区別する）。部分はルートを
    # 除いたもので、絶対パスと相対パスは子・親にならない。
    def _path_expansion10(
        self, name: str, values: list[object], line: int
    ) -> object:
        def split_parts(text: str) -> tuple[str, list[str]]:
            normalized = os.path.normpath(text)
            normalized_path = Path(normalized)
            parts = [
                part
                for part in normalized_path.parts
                if part != normalized_path.anchor
            ]
            if normalized == ".":
                parts = []
            return normalized_path.anchor, parts

        target_text = self._require_path(values[0], line, name)
        anchor, parts = split_parts(target_text)

        def rebuild(new_parts: list[str]) -> str:
            if anchor:
                return str(Path(anchor, *new_parts))
            return str(Path(*new_parts)) if new_parts else "."

        if name in (
            "is_path_child",
            "is_path_parent",
            "is_same_path_depth",
        ):
            other_text = self._require_path(values[1], line, name)
            other_anchor, other_parts = split_parts(other_text)
            if name == "is_same_path_depth":
                return len(parts) == len(other_parts)
            if bool(anchor) != bool(other_anchor):
                return False
            if anchor != other_anchor:
                return False
            if name == "is_path_child":
                return (
                    len(parts) == len(other_parts) + 1
                    and parts[:-1] == other_parts
                )
            return (
                len(other_parts) == len(parts) + 1
                and other_parts[:-1] == parts
            )
        if name in (
            "first_path_part",
            "last_path_part",
            "center_path_parts",
        ):
            if not parts:
                raise AslRuntimeError(
                    f"line {line}: {name} のパスには"
                    "取り出せる部分がありません"
                )
            if name == "first_path_part":
                return parts[0]
            if name == "last_path_part":
                return parts[-1]
            middle = len(parts) // 2
            if len(parts) % 2:
                return [parts[middle]]
            return [parts[middle - 1], parts[middle]]
        if name == "duplicate_path_part":
            position = self._require_integer(
                values[1], line, name, "位置"
            )
            if position < 0 or position >= len(parts):
                if not parts:
                    raise AslRuntimeError(
                        f"line {line}: {name} のパスには"
                        "取り出せる部分がありません"
                    )
                raise AslRuntimeError(
                    f"line {line}: {name} の位置が範囲外です"
                    f"（0 から {len(parts) - 1} までです）"
                )
            duplicated = list(parts)
            duplicated.insert(position + 1, parts[position])
            return rebuild(duplicated)
        if name == "rotate_path_parts":
            shift = self._require_integer(
                values[1], line, name, "ずらす数"
            )
            if not parts:
                return rebuild(parts)
            offset = shift % len(parts)
            return rebuild(parts[offset:] + parts[:offset])
        if name == "sort_path_parts":
            return rebuild(sorted(parts))
        seen: set[str] = set()
        unique: list[str] = []
        for part in parts:
            if part not in seen:
                seen.add(part)
                unique.append(part)
        return rebuild(unique)

    # 📁 指定より大きいファイルの一覧と件数、拡張子別の平均の
    # 大きさ（Phase 128）。直下の通常ファイルだけが対象で、
    # 隠しファイルも含み、リンクと入れ子は数えない。同じ
    # 大きさのファイルは「より大きい」に含めない。拡張子が
    # 無いファイルは空の文字列のキーにまとめる。
    def _file_expansion10(
        self,
        name: str,
        values: list[object],
        path: Path,
        path_text: str,
        line: int,
    ) -> object:
        threshold = 0
        if name in ("list_larger_files", "count_larger_files"):
            threshold = self._require_integer(
                values[1], line, name, "大きさ"
            )
            if threshold < 0:
                raise AslRuntimeError(
                    f"line {line}: {name} の大きさが範囲外です"
                    "（0 以上です）"
                )
        if not path.is_dir():
            if path.is_symlink() or path.exists():
                raise AslRuntimeError(
                    f"line {line}: フォルダではありません: {path_text}"
                )
            raise AslRuntimeError(
                f"line {line}: フォルダが見つかりません: {path_text}"
            )
        try:
            entries = list(path.iterdir())
        except OSError as error:
            raise AslRuntimeError(
                f"line {line}: フォルダの一覧を読めません: "
                f"{path_text} ({error})"
            ) from None
        try:
            files = [
                (entry, entry.stat().st_size)
                for entry in entries
                if entry.is_file() and not entry.is_symlink()
            ]
        except OSError as error:
            raise AslRuntimeError(
                f"line {line}: ファイルの情報を読めません: "
                f"{path_text} ({error})"
            ) from None
        if name == "list_larger_files":
            return sorted(
                entry.name for entry, size in files if size > threshold
            )
        if name == "count_larger_files":
            return sum(1 for _entry, size in files if size > threshold)
        totals: dict[str, int] = {}
        counts: dict[str, int] = {}
        for entry, size in files:
            extension = _path_suffix(entry).removeprefix(".")
            totals[extension] = totals.get(extension, 0) + size
            counts[extension] = counts.get(extension, 0) + 1
        return {
            key: totals[key] / counts[key] for key in sorted(totals)
        }

    # 📁 前半・後半・偶奇位置の部分の抽出、最短・最長の
    # 部分の取り除き、範囲の並び替えと回転、長さ範囲の
    # 部分と件数、部分の種類数（Phase 139）。実在は確かめず
    # `.` や `..` を整理してから部分に分け、絶対パスは
    # ルートを保つ。奇数個では真ん中の部分を前半に入れる。
    def _path_expansion11(
        self, name: str, values: list[object], line: int
    ) -> object:
        target_text = self._require_path(values[0], line, name)
        normalized = os.path.normpath(target_text)
        normalized_path = Path(normalized)
        anchor = normalized_path.anchor
        parts = [
            part
            for part in normalized_path.parts
            if part != anchor
        ]
        if normalized == ".":
            parts = []

        def rebuild(new_parts: list[str]) -> str:
            if anchor:
                return str(Path(anchor, *new_parts))
            return str(Path(*new_parts)) if new_parts else "."

        if name in (
            "first_half_path_parts",
            "second_half_path_parts",
        ):
            middle = (len(parts) + 1) // 2
            if name == "first_half_path_parts":
                return parts[:middle]
            return parts[middle:]
        if name in (
            "even_index_path_parts",
            "odd_index_path_parts",
        ):
            start = 0 if name == "even_index_path_parts" else 1
            return parts[start::2]
        if name in (
            "remove_shortest_path_part",
            "remove_longest_path_part",
        ):
            if not parts:
                raise AslRuntimeError(
                    f"line {line}: {name} のパスには"
                    "取り除ける部分がありません"
                )
            lengths = [len(part) for part in parts]
            target = (
                min(lengths)
                if name == "remove_shortest_path_part"
                else max(lengths)
            )
            removed = list(parts)
            del removed[lengths.index(target)]
            return rebuild(removed)
        if name in (
            "sort_range_path_parts",
            "rotate_range_path_parts",
        ):
            start = self._require_integer(
                values[1], line, name, "開始位置"
            )
            end = self._require_integer(
                values[2], line, name, "終了位置"
            )
            if start < 0 or end < start or end > len(parts):
                raise AslRuntimeError(
                    f"line {line}: {name} の範囲が範囲外です"
                    f"（0 から {len(parts)} までで、"
                    "開始位置は終了位置以下です）"
                )
            changed = list(parts)
            if name == "sort_range_path_parts":
                changed[start:end] = sorted(parts[start:end])
            else:
                shift = self._require_integer(
                    values[3], line, name, "ずらす数"
                )
                segment = parts[start:end]
                if segment:
                    offset = shift % len(segment)
                    changed[start:end] = (
                        segment[offset:] + segment[:offset]
                    )
            return rebuild(changed)
        if name in (
            "path_parts_between_lengths",
            "count_path_parts_between",
        ):
            lower = self._require_integer(
                values[1], line, name, "下限"
            )
            upper = self._require_integer(
                values[2], line, name, "上限"
            )
            if lower < 0 or upper < lower:
                raise AslRuntimeError(
                    f"line {line}: {name} の長さの範囲が"
                    "範囲外です（下限・上限は 0 以上で、"
                    "下限は上限以下です）"
                )
            matched = [
                part
                for part in parts
                if lower <= len(part) <= upper
            ]
            if name == "path_parts_between_lengths":
                return matched
            return len(matched)
        return len(set(parts))

    # 📁 指定より小さいファイルの一覧と件数（Phase 139）。
    # 直下の通常ファイルだけが対象で、隠しファイルも含み、
    # リンクと入れ子は数えない。同じ大きさのファイルは
    # 「より小さい」に含めない。
    def _file_expansion11(
        self,
        name: str,
        values: list[object],
        path: Path,
        path_text: str,
        line: int,
    ) -> object:
        threshold = self._require_integer(
            values[1], line, name, "大きさ"
        )
        if threshold < 0:
            raise AslRuntimeError(
                f"line {line}: {name} の大きさが範囲外です"
                "（0 以上です）"
            )
        if not path.is_dir():
            if path.is_symlink() or path.exists():
                raise AslRuntimeError(
                    f"line {line}: フォルダではありません: {path_text}"
                )
            raise AslRuntimeError(
                f"line {line}: フォルダが見つかりません: {path_text}"
            )
        try:
            entries = list(path.iterdir())
        except OSError as error:
            raise AslRuntimeError(
                f"line {line}: フォルダの一覧を読めません: "
                f"{path_text} ({error})"
            ) from None
        try:
            files = [
                (entry, entry.stat().st_size)
                for entry in entries
                if entry.is_file() and not entry.is_symlink()
            ]
        except OSError as error:
            raise AslRuntimeError(
                f"line {line}: ファイルの情報を読めません: "
                f"{path_text} ({error})"
            ) from None
        if name == "list_smaller_files":
            return sorted(
                entry.name for entry, size in files if size < threshold
            )
        return sum(1 for _entry, size in files if size < threshold)

    # 📁 3 等分・短い長い部分の取り除きと保持・隣り合う
    # 長さの差・範囲の降順・境界件数（Phase 150）。実在は
    # 確かめず `.` や `..` を整理してから部分に分け、
    # 絶対パスはルートを保つ。同じ長さが複数ある場合は
    # 最初に現れたものから取り除き・保持する。
    def _path_expansion12(
        self, name: str, values: list[object], line: int
    ) -> object:
        target_text = self._require_path(values[0], line, name)
        normalized = os.path.normpath(target_text)
        normalized_path = Path(normalized)
        anchor = normalized_path.anchor
        parts = [
            part
            for part in normalized_path.parts
            if part != anchor
        ]
        if normalized == ".":
            parts = []

        def rebuild(new_parts: list[str]) -> str:
            if anchor:
                return str(Path(anchor, *new_parts))
            return str(Path(*new_parts)) if new_parts else "."

        if name in (
            "first_third_path_parts",
            "middle_third_path_parts",
            "last_third_path_parts",
        ):
            base, extra = divmod(len(parts), 3)
            sizes = [
                base + (1 if index < extra else 0)
                for index in range(3)
            ]
            chunks = []
            start = 0
            for size in sizes:
                chunks.append(parts[start : start + size])
                start += size
            index = (
                0
                if name == "first_third_path_parts"
                else 1
                if name == "middle_third_path_parts"
                else 2
            )
            return chunks[index]
        if name in (
            "drop_shortest_path_parts",
            "drop_longest_path_parts",
            "keep_shortest_path_parts",
            "keep_longest_path_parts",
        ):
            count = self._require_integer(
                values[1], line, name, "個数"
            )
            if count < 0 or count > len(parts):
                raise AslRuntimeError(
                    f"line {line}: {name} の個数は 0 から"
                    f"部分の個数（{len(parts)} 個）までで"
                    "書いてください"
                )
            shortest = name in (
                "drop_shortest_path_parts",
                "keep_shortest_path_parts",
            )
            order = sorted(
                range(len(parts)),
                key=lambda i: (
                    len(parts[i]) if shortest else -len(parts[i]),
                    i,
                ),
            )
            if name.startswith("keep_"):
                return rebuild([parts[i] for i in order[:count]])
            removed = set(order[:count])
            return rebuild(
                [
                    part
                    for i, part in enumerate(parts)
                    if i not in removed
                ]
            )
        if name == "adjacent_path_part_length_differences":
            return [
                abs(len(parts[i + 1]) - len(parts[i]))
                for i in range(len(parts) - 1)
            ]
        if name == "reverse_sort_range_path_parts":
            start = self._require_integer(
                values[1], line, name, "開始位置"
            )
            end = self._require_integer(
                values[2], line, name, "終了位置"
            )
            if start < 0 or end < start or end > len(parts):
                raise AslRuntimeError(
                    f"line {line}: {name} の範囲が範囲外です"
                    f"（0 から {len(parts)} までで、"
                    "開始位置は終了位置以下です）"
                )
            changed = list(parts)
            changed[start:end] = sorted(
                parts[start:end], reverse=True
            )
            return rebuild(changed)
        bound = self._require_integer(
            values[1], line, name, "境界"
        )
        if bound < 0:
            raise AslRuntimeError(
                f"line {line}: {name} の境界が範囲外です"
                "（0 以上です）"
            )
        if name == "count_path_parts_longer_than":
            return sum(1 for part in parts if len(part) > bound)
        return sum(1 for part in parts if len(part) < bound)

    # 📁 大きさの範囲内のファイルの一覧と件数
    # （Phase 150）。直下の通常ファイルだけが対象で、
    # 隠しファイルも含み、リンクと入れ子は数えない。
    # 下限から上限まで（両端を含む）に入るものを数える。
    def _file_expansion12(
        self,
        name: str,
        values: list[object],
        path: Path,
        path_text: str,
        line: int,
    ) -> object:
        lower = self._require_integer(
            values[1], line, name, "下限"
        )
        upper = self._require_integer(
            values[2], line, name, "上限"
        )
        if lower < 0 or upper < lower:
            raise AslRuntimeError(
                f"line {line}: {name} の大きさの範囲が"
                "範囲外です（下限・上限は 0 以上で、"
                "下限は上限以下です）"
            )
        if not path.is_dir():
            if path.is_symlink() or path.exists():
                raise AslRuntimeError(
                    f"line {line}: フォルダではありません: {path_text}"
                )
            raise AslRuntimeError(
                f"line {line}: フォルダが見つかりません: {path_text}"
            )
        try:
            entries = list(path.iterdir())
        except OSError as error:
            raise AslRuntimeError(
                f"line {line}: フォルダの一覧を読めません: "
                f"{path_text} ({error})"
            ) from None
        try:
            files = [
                (entry, entry.stat().st_size)
                for entry in entries
                if entry.is_file() and not entry.is_symlink()
            ]
        except OSError as error:
            raise AslRuntimeError(
                f"line {line}: ファイルの情報を読めません: "
                f"{path_text} ({error})"
            ) from None
        matched = [
            entry.name
            for entry, size in files
            if lower <= size <= upper
        ]
        if name == "list_files_between_sizes":
            return sorted(matched)
        return len(matched)

    # 📁 パスの部分の 4 等分・境界の件数と抽出・隣り合う
    # 長さの最大・最小・平均（Phase 161）。実在は確かめず
    # 「.」や「..」を整理してから部分に分け、絶対パスは
    # ルートを除いて分ける（拡充 13 と同じ流儀）。
    def _path_expansion13(
        self, name: str, values: list[object], line: int
    ) -> object:
        target_text = self._require_path(values[0], line, name)
        normalized = os.path.normpath(target_text)
        normalized_path = Path(normalized)
        anchor = normalized_path.anchor
        parts = [
            part
            for part in normalized_path.parts
            if part != anchor
        ]
        if normalized == ".":
            parts = []

        if name in (
            "first_quarter_path_parts",
            "second_quarter_path_parts",
            "third_quarter_path_parts",
            "fourth_quarter_path_parts",
        ):
            # 📁 4 つに分けたときの大きさの差は 1 個までで、
            # 余りは先の部分から順に 1 個ずつ多くする
            # （3 等分と同じ流儀）。
            base, extra = divmod(len(parts), 4)
            sizes = [
                base + (1 if index < extra else 0)
                for index in range(4)
            ]
            starts = [0]
            for size in sizes[:-1]:
                starts.append(starts[-1] + size)
            index = (
                "first_quarter_path_parts",
                "second_quarter_path_parts",
                "third_quarter_path_parts",
                "fourth_quarter_path_parts",
            ).index(name)
            start = starts[index]
            return parts[start : start + sizes[index]]
        if name in (
            "adjacent_path_part_length_maxima",
            "adjacent_path_part_length_minima",
            "adjacent_path_part_length_averages",
        ):
            lengths = [len(part) for part in parts]
            pairs = list(zip(lengths, lengths[1:], strict=False))
            if name == "adjacent_path_part_length_maxima":
                return [max(left, right) for left, right in pairs]
            if name == "adjacent_path_part_length_minima":
                return [min(left, right) for left, right in pairs]
            # 📁 隣り合う部分の長さの平均。合計は math.fsum
            # 経由で求め、版によらず同じ結果にする。部分が
            # 1 個以下なら空のリスト。
            return [
                self._sum_statistic([left, right]) / 2
                for left, right in pairs
            ]
        bound = self._require_integer(
            values[1], line, name, "境界"
        )
        if bound < 0:
            raise AslRuntimeError(
                f"line {line}: {name} の境界が範囲外です"
                "（0 以上です）"
            )
        if name == "count_path_parts_at_least_length":
            return sum(1 for part in parts if len(part) >= bound)
        if name == "count_path_parts_at_most_length":
            return sum(1 for part in parts if len(part) <= bound)
        if name == "path_parts_longer_than":
            return [part for part in parts if len(part) > bound]
        return [part for part in parts if len(part) < bound]

    # 📁 指定の大きさ以上のファイルの一覧と件数
    # （Phase 161）。直下の通常ファイルだけが対象で、
    # 隠しファイルも含み、リンクと入れ子は数えない。
    # 境界そのものの大きさも数える。
    def _file_expansion13(
        self,
        name: str,
        values: list[object],
        path: Path,
        path_text: str,
        line: int,
    ) -> object:
        bound = self._require_integer(
            values[1], line, name, "境界"
        )
        if bound < 0:
            raise AslRuntimeError(
                f"line {line}: {name} の境界が範囲外です"
                "（0 以上です）"
            )
        if not path.is_dir():
            if path.is_symlink() or path.exists():
                raise AslRuntimeError(
                    f"line {line}: フォルダではありません: {path_text}"
                )
            raise AslRuntimeError(
                f"line {line}: フォルダが見つかりません: {path_text}"
            )
        try:
            entries = list(path.iterdir())
        except OSError as error:
            raise AslRuntimeError(
                f"line {line}: フォルダの一覧を読めません: "
                f"{path_text} ({error})"
            ) from None
        try:
            files = [
                (entry, entry.stat().st_size)
                for entry in entries
                if entry.is_file() and not entry.is_symlink()
            ]
        except OSError as error:
            raise AslRuntimeError(
                f"line {line}: ファイルの情報を読めません: "
                f"{path_text} ({error})"
            ) from None
        matched = [
            entry.name for entry, size in files if size >= bound
        ]
        if name == "list_files_at_least_size":
            return sorted(matched)
        return len(matched)

    # 📁 パスの部分の 5 等分・境界の抽出と件数・隣り合う
    # 長さの和（Phase 165）。実在は確かめず「.」や「..」を
    # 整理してから部分に分け、絶対パスはルートを除いて
    # 分ける（拡充 14 と同じ流儀）。
    def _path_expansion14(
        self, name: str, values: list[object], line: int
    ) -> object:
        target_text = self._require_path(values[0], line, name)
        normalized = os.path.normpath(target_text)
        normalized_path = Path(normalized)
        anchor = normalized_path.anchor
        parts = [
            part
            for part in normalized_path.parts
            if part != anchor
        ]
        if normalized == ".":
            parts = []

        fifths = (
            "first_fifth_path_parts",
            "second_fifth_path_parts",
            "third_fifth_path_parts",
            "fourth_fifth_path_parts",
            "fifth_fifth_path_parts",
        )
        if name in fifths:
            # 📁 5 つに分けたときの大きさの差は 1 個までで、
            # 余りは先の部分から順に 1 個ずつ多くする
            # （4 等分と同じ流儀）。
            base, extra = divmod(len(parts), 5)
            sizes = [
                base + (1 if index < extra else 0)
                for index in range(5)
            ]
            starts = [0]
            for size in sizes[:-1]:
                starts.append(starts[-1] + size)
            index = fifths.index(name)
            start = starts[index]
            return parts[start : start + sizes[index]]
        if name == "adjacent_path_part_length_sums":
            lengths = [len(part) for part in parts]
            return [
                left + right
                for left, right in zip(
                    lengths, lengths[1:], strict=False
                )
            ]
        bound = self._require_integer(
            values[1], line, name, "境界"
        )
        if bound < 0:
            raise AslRuntimeError(
                f"line {line}: {name} の境界が範囲外です"
                "（0 以上です）"
            )
        if name == "path_parts_at_least_length":
            return [part for part in parts if len(part) >= bound]
        if name == "path_parts_at_most_length":
            return [part for part in parts if len(part) <= bound]
        if name == "path_parts_exactly_length":
            return [part for part in parts if len(part) == bound]
        return sum(1 for part in parts if len(part) == bound)

    # 📁 指定の大きさ以下・ちょうどのファイルの一覧と件数
    # （Phase 165）。直下の通常ファイルだけが対象で、隠し
    # ファイルも含み、リンクと入れ子は数えない。境界その
    # ものの大きさも数える。
    def _file_expansion14(
        self,
        name: str,
        values: list[object],
        path: Path,
        path_text: str,
        line: int,
    ) -> object:
        bound = self._require_integer(
            values[1], line, name, "境界"
        )
        if bound < 0:
            raise AslRuntimeError(
                f"line {line}: {name} の境界が範囲外です"
                "（0 以上です）"
            )
        if not path.is_dir():
            if path.is_symlink() or path.exists():
                raise AslRuntimeError(
                    f"line {line}: フォルダではありません: {path_text}"
                )
            raise AslRuntimeError(
                f"line {line}: フォルダが見つかりません: {path_text}"
            )
        try:
            entries = list(path.iterdir())
        except OSError as error:
            raise AslRuntimeError(
                f"line {line}: フォルダの一覧を読めません: "
                f"{path_text} ({error})"
            ) from None
        try:
            files = [
                (entry, entry.stat().st_size)
                for entry in entries
                if entry.is_file() and not entry.is_symlink()
            ]
        except OSError as error:
            raise AslRuntimeError(
                f"line {line}: ファイルの情報を読めません: "
                f"{path_text} ({error})"
            ) from None
        if name in (
            "list_files_at_most_size",
            "count_files_at_most_size",
        ):
            matched = [
                entry.name for entry, size in files if size <= bound
            ]
        else:
            matched = [
                entry.name for entry, size in files if size == bound
            ]
        if name.startswith("list_"):
            return sorted(matched)
        return len(matched)

    # 📁 パスの部分の 6 等分・ちょうどでない長さの抽出と
    # 件数・最短と最長の長さ・隣り合う長さの積
    # （Phase 169）。実在は確かめず「.」や「..」を整理して
    # から部分に分け、絶対パスはルートを除いて分ける
    # （拡充 15 と同じ流儀）。部分が無いときの最短・最長は 0。
    def _path_expansion15(
        self, name: str, values: list[object], line: int
    ) -> object:
        target_text = self._require_path(values[0], line, name)
        normalized = os.path.normpath(target_text)
        normalized_path = Path(normalized)
        anchor = normalized_path.anchor
        parts = [
            part
            for part in normalized_path.parts
            if part != anchor
        ]
        if normalized == ".":
            parts = []

        sixths = (
            "first_sixth_path_parts",
            "second_sixth_path_parts",
            "third_sixth_path_parts",
            "fourth_sixth_path_parts",
            "fifth_sixth_path_parts",
            "sixth_sixth_path_parts",
        )
        if name in sixths:
            # 📁 6 つに分けたときの大きさの差は 1 個までで、
            # 余りは先の部分から順に 1 個ずつ多くする
            # （5 等分と同じ流儀）。
            base, extra = divmod(len(parts), 6)
            sizes = [
                base + (1 if index < extra else 0)
                for index in range(6)
            ]
            starts = [0]
            for size in sizes[:-1]:
                starts.append(starts[-1] + size)
            index = sixths.index(name)
            start = starts[index]
            return parts[start : start + sizes[index]]
        if name == "adjacent_path_part_length_products":
            lengths = [len(part) for part in parts]
            return [
                left * right
                for left, right in zip(
                    lengths, lengths[1:], strict=False
                )
            ]
        if name in (
            "shortest_path_part_length",
            "longest_path_part_length",
        ):
            if not parts:
                return 0
            lengths = [len(part) for part in parts]
            if name == "shortest_path_part_length":
                return min(lengths)
            return max(lengths)
        bound = self._require_integer(
            values[1], line, name, "境界"
        )
        if bound < 0:
            raise AslRuntimeError(
                f"line {line}: {name} の境界が範囲外です"
                "（0 以上です）"
            )
        if name == "path_parts_not_exactly_length":
            return [part for part in parts if len(part) != bound]
        return sum(1 for part in parts if len(part) != bound)

    # 📁 ちょうどでない大きさのファイルの一覧と件数
    # （Phase 169）。直下の通常ファイルだけが対象で、隠し
    # ファイルも含み、リンクと入れ子は数えない。
    def _file_expansion15(
        self,
        name: str,
        values: list[object],
        path: Path,
        path_text: str,
        line: int,
    ) -> object:
        bound = self._require_integer(
            values[1], line, name, "境界"
        )
        if bound < 0:
            raise AslRuntimeError(
                f"line {line}: {name} の境界が範囲外です"
                "（0 以上です）"
            )
        if not path.is_dir():
            if path.is_symlink() or path.exists():
                raise AslRuntimeError(
                    f"line {line}: フォルダではありません: {path_text}"
                )
            raise AslRuntimeError(
                f"line {line}: フォルダが見つかりません: {path_text}"
            )
        try:
            entries = list(path.iterdir())
        except OSError as error:
            raise AslRuntimeError(
                f"line {line}: フォルダの一覧を読めません: "
                f"{path_text} ({error})"
            ) from None
        try:
            files = [
                (entry, entry.stat().st_size)
                for entry in entries
                if entry.is_file() and not entry.is_symlink()
            ]
        except OSError as error:
            raise AslRuntimeError(
                f"line {line}: ファイルの情報を読めません: "
                f"{path_text} ({error})"
            ) from None
        matched = [
            entry.name for entry, size in files if size != bound
        ]
        if name.startswith("list_"):
            return sorted(matched)
        return len(matched)

    # 📁 名前変更と複写（Phase 25）。移動先・複写先にすでに
    # 何かあれば上書きせずエラーで止める（取り返しがつかない
    # ため）。フォルダは対象にしない。
    def _move_or_copy(
        self,
        name: str,
        values: list[object],
        path: Path,
        path_text: str,
        line: int,
    ) -> str:
        action = "名前を変更できません" if name == "rename_file" else "複写できません"
        dest_text = self._require_path(values[1], line, name)
        dest = Path(dest_text)
        self._require_file(
            path,
            path_text,
            line,
            action,
            follow_symlink=name == "copy_file",
        )
        if dest.is_symlink() or dest.exists():
            raise AslRuntimeError(
                f"line {line}: ファイル{action}"
                f"（移動先にすでにあります）: {dest_text}"
            )
        try:
            if name == "rename_file":
                self._rename_no_overwrite(path, dest)
            else:
                # 📁 "xb" で開くので、確認の後で作られたファイルも
                # 上書きしない。内容は少しずつ写し、途中で失敗
                # したら中途半端な複写先を残さない。
                try:
                    with path.open("rb") as source, dest.open(
                        "xb"
                    ) as target:
                        while chunk := source.read(1024 * 1024):
                            target.write(chunk)
                except OSError:
                    dest.unlink(missing_ok=True)
                    raise
        except OSError as error:
            raise AslRuntimeError(
                f"line {line}: {self._file_error(action, dest_text, error)}"
            ) from None
        return dest_text

    @staticmethod
    def _rename_no_overwrite(path: Path, dest: Path) -> None:
        # 📁 確認と実行の間に移動先が作られても上書きしない。
        # 同じファイルシステムではリンクを作ってから元を消す
        # （リンク作成は移動先があると失敗する）。使えない
        # 環境では空ファイルで移動先を確保してから置き換える。
        try:
            os.link(path, dest, follow_symlinks=False)
        except FileExistsError:
            raise
        except (OSError, NotImplementedError):
            with dest.open("xb"):
                pass
            try:
                os.replace(path, dest)
            except OSError:
                dest.unlink(missing_ok=True)
                raise
            return
        try:
            path.unlink()
        except OSError:
            dest.unlink(missing_ok=True)
            raise

    # 📁 削除・名前変更・複写・大きさの対象がファイルか確かめる
    # （Phase 25）。無い対象とフォルダはエラーで止める。
    # リンクはリンク自体を対象にする（削除・名前変更では
    # リンク先を消したり動かしたりしない）。
    @staticmethod
    def _require_file(
        path: Path,
        path_text: str,
        line: int,
        action: str,
        *,
        follow_symlink: bool = False,
    ) -> None:
        # 📁 大きさ・更新日時・複写はリンク先の通常ファイルが
        # 対象。フォルダへのリンクや特殊ファイルは弾く。
        if follow_symlink:
            if path.is_file():
                return
        elif path.is_symlink() or path.is_file():
            return
        if path.is_dir():
            raise AslRuntimeError(
                f"line {line}: ファイル{action}"
                f"（フォルダです）: {path_text}"
            )
        if path.exists():
            raise AslRuntimeError(
                f"line {line}: ファイル{action}"
                f"（ファイルではありません）: {path_text}"
            )
        raise AslRuntimeError(
            f"line {line}: ファイルが見つかりません: {path_text}"
        )

    @staticmethod
    def _folder_error(path_text: str, error: OSError) -> str:
        # 📁 フォルダ作成の失敗を理由が分かる日本語にする。
        if isinstance(error, FileNotFoundError):
            return f"フォルダを作れません（親フォルダがありません）: {path_text}"
        if isinstance(error, NotADirectoryError) or any(
            parent.is_file()
            for parent in Path(path_text).parents
        ):
            # 📁 Windows ではファイルの下のパスが
            # FileNotFoundError になるため、実体でも判定する。
            return f"フォルダを作れません（途中のフォルダがありません）: {path_text}"
        if isinstance(error, PermissionError):
            return f"フォルダを作れません（権限がありません）: {path_text}"
        if isinstance(error, FileExistsError):
            return f"フォルダを作れません（すでにあります）: {path_text}"
        return f"フォルダを作れません: {path_text} ({error})"

    @staticmethod
    def _require_path(value: object, line: int, name: str) -> str:
        if not isinstance(value, str):
            raise AslRuntimeError(
                f"line {line}: {name} のパスは文字列で書いてください"
            )
        if not value.strip():
            raise AslRuntimeError(
                f"line {line}: {name} のパスは空にできません"
            )
        if "\x00" in value:
            raise AslRuntimeError(
                f"line {line}: {name} のパスに使えない文字が"
                "含まれています"
            )
        return value

    @staticmethod
    def _file_error(action: str, path_text: str, error: OSError) -> str:
        # 📁 よくある失敗は理由が分かる日本語にし、それ以外は
        # OS の説明を添える。パスは書かれた形のまま示す。
        if isinstance(error, IsADirectoryError) or Path(
            path_text
        ).is_dir():
            # 📁 Windows ではディレクトリへの読み書きが
            # PermissionError になるため、実体でも判定する。
            return f"ファイル{action}（ディレクトリです）: {path_text}"
        if isinstance(error, NotADirectoryError) or any(
            parent.is_file()
            for parent in Path(path_text).parents
        ):
            # 📁 Windows ではファイルの下のパスが
            # FileNotFoundError になるため、実体でも判定する。
            return (
                f"ファイル{action}"
                f"（途中のフォルダがありません）: {path_text}"
            )
        if isinstance(error, FileNotFoundError):
            return f"ファイルが見つかりません: {path_text}"
        if isinstance(error, PermissionError):
            return f"ファイル{action}（権限がありません）: {path_text}"
        if isinstance(error, FileExistsError):
            return f"ファイル{action}（移動先にすでにあります）: {path_text}"
        return f"ファイル{action}: {path_text} ({error})"
