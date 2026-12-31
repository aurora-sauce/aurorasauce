# 📁 ファイルとパスの組み込み（前半）
# Evaluator のミックスインとして使う。単体では使わない。
# メソッド本文は分割前の evaluator.py からそのまま移した。


import datetime
import os
from pathlib import Path

from ._evaluator_common import AslRuntimeError, _path_suffix


class _FileMixin:
    """📁 ファイルとパスの組み込み（前半）。Evaluator のミックスインとして使う。"""

    @staticmethod
    def _is_absolute_path_text(text: str) -> bool:
        # 📁 「/」始まりも OS によらず絶対パスとして扱う
        # （Windows の Path はドライブ文字が無いと相対扱い）。
        return Path(text).is_absolute() or text.startswith(("/", "\\"))

    @classmethod
    def _normalize_path_result(cls, result: object) -> object:
        # 📁 パス結果の区切りを「/」にそろえる（リストの中も）。
        if isinstance(result, str):
            if os.name != "nt":
                # 📁 POSIX では「\\」は区切りではなく名前の一部
                # なので、そのまま返す。
                return result
            # 📁 Windows の拡張パス接頭辞（\\?\）も取り除く。
            return result.replace("\\", "/").removeprefix("//?/")
        if isinstance(result, list):
            return [cls._normalize_path_result(item) for item in result]
        return result

    # 📌 ファイルの読み書き（Phase 12）と操作の拡充（Phase 25）
    def _file_builtin(
        self, name: str, values: list[object], line: int
    ) -> object:
        # 📁 相対パスは作業フォルダ基準（import の「取り込む
        # ファイルのフォルダ基準」とは違う。データファイルは
        # 実行する場所から見た場所で扱う）。絶対パスも書ける。
        # 内容は UTF-8 の文字列で、改行変換はしない（バイト列の
        # まま読み書きするので、書いた内容をそのまま読み戻せる）。
        # 📁 パス操作（Phase 34）は文字列だけを扱い、ファイルや
        # フォルダの実在は確かめない。区切りは「/」でも「\\」でも
        # 読み、結果は OS によらず「/」区切りで返す。
        if name == "join_path":
            parts = [
                self._require_path(value, line, name) for value in values
            ]
            for part in parts[1:]:
                if self._is_absolute_path_text(part):
                    raise AslRuntimeError(
                        f"line {line}: {name} の 2 つ目以降のパスは"
                        "絶対パスにできません"
                        "（前の部分が消えてしまうためです）"
                    )
            return str(Path(parts[0], *parts[1:]))
        if name in (
            "path_name",
            "path_folder",
            "path_extension",
            "path_stem",
            "is_absolute_path",
        ):
            target = Path(self._require_path(values[0], line, name))
            if name == "path_name":
                return target.name
            if name == "path_folder":
                # 📁 フォルダ部分が無い相対パスは空の文字列。
                # ルート直下はルートそのものを返す。
                parent = str(target.parent)
                return "" if parent == "." else parent
            if name == "path_extension":
                # 📁 拡張子は点なしで返す。隠しファイルの先頭の
                # 点や末尾の点は拡張子として扱わない。
                return _path_suffix(target).removeprefix(".")
            if name == "path_stem":
                # 📁 末尾の点だけの名前は点を取り除く
                # （"memo." は "memo"）。隠しファイルの先頭の
                # 点は名前の一部として残す。
                if (
                    not _path_suffix(target)
                    and target.name.endswith(".")
                    and target.name not in (".", "..")
                ):
                    return target.name[:-1]
                return target.stem
            return self._is_absolute_path_text(values[0])
        # 📁 パスの形だけを扱う拡充（Phase 40）。実在は確かめず、
        # 区切りは実行環境の流儀で読んで返す。
        if name in ("path_parts", "normalize_path"):
            target_text = self._require_path(values[0], line, name)
            if name == "path_parts":
                return list(Path(target_text).parts)
            return os.path.normpath(target_text)
        if name == "replace_extension":
            return self._replace_extension(values, line)
        if name == "relative_path":
            return self._relative_path(values, line)
        if name in (
            "path_ancestors",
            "path_depth",
            "path_extensions",
            "strip_extensions",
            "is_relative_path",
            "is_hidden_path",
            "has_extension",
            "is_same_path",
            "is_path_inside",
            "common_path",
            "with_path_name",
            "add_path_suffix",
        ):
            return self._path_expansion3(name, values, line)
        # 📁 list_files は引数なしで作業フォルダそのものを指す。
        if name in (
            "absolute_path",
            "split_path",
            "with_path_folder",
            "add_path_prefix",
            "is_path_root",
        ):
            return self._path_expansion4(name, values, line)
        if name in (
            "sanitize_file_name",
            "contract_home_path",
            "lower_path_extension",
            "upper_path_extension",
            "unique_path",
            "is_same_entry",
        ):
            return self._path_expansion6(name, values, line)
        if name in (
            "has_same_extension",
            "has_same_folder",
            "parent_path",
            "insert_path_part",
            "remove_path_part",
            "replace_path_part",
        ):
            return self._path_expansion7(name, values, line)
        if name in (
            "has_same_name",
            "is_path_ancestor",
            "path_part",
            "drop_first_path_part",
            "drop_last_path_part",
            "reverse_path_parts",
            "take_path_parts",
        ):
            return self._path_expansion8(name, values, line)
        if name in (
            "has_same_stem",
            "is_path_descendant",
            "take_last_path_parts",
            "drop_path_parts",
            "drop_last_path_parts",
            "slice_path_parts",
            "move_path_part",
            "swap_path_parts",
        ):
            return self._path_expansion9(name, values, line)
        if name in (
            "is_path_child",
            "is_path_parent",
            "is_same_path_depth",
            "first_path_part",
            "last_path_part",
            "center_path_parts",
            "duplicate_path_part",
            "rotate_path_parts",
            "sort_path_parts",
            "unique_path_parts",
        ):
            return self._path_expansion10(name, values, line)
        if name in (
            "first_half_path_parts",
            "second_half_path_parts",
            "even_index_path_parts",
            "odd_index_path_parts",
            "remove_shortest_path_part",
            "remove_longest_path_part",
            "sort_range_path_parts",
            "rotate_range_path_parts",
            "path_parts_between_lengths",
            "count_path_parts_between",
            "count_distinct_path_parts",
        ):
            return self._path_expansion11(name, values, line)
        if name in (
            "first_third_path_parts",
            "middle_third_path_parts",
            "last_third_path_parts",
            "drop_shortest_path_parts",
            "drop_longest_path_parts",
            "keep_shortest_path_parts",
            "keep_longest_path_parts",
            "adjacent_path_part_length_differences",
            "reverse_sort_range_path_parts",
            "count_path_parts_longer_than",
            "count_path_parts_shorter_than",
        ):
            return self._path_expansion12(name, values, line)
        if name in (
            "first_quarter_path_parts",
            "second_quarter_path_parts",
            "third_quarter_path_parts",
            "fourth_quarter_path_parts",
            "count_path_parts_at_least_length",
            "count_path_parts_at_most_length",
            "path_parts_longer_than",
            "path_parts_shorter_than",
            "adjacent_path_part_length_maxima",
            "adjacent_path_part_length_minima",
            "adjacent_path_part_length_averages",
        ):
            return self._path_expansion13(name, values, line)
        if name in (
            "first_fifth_path_parts",
            "second_fifth_path_parts",
            "third_fifth_path_parts",
            "fourth_fifth_path_parts",
            "fifth_fifth_path_parts",
            "path_parts_at_least_length",
            "path_parts_at_most_length",
            "path_parts_exactly_length",
            "count_path_parts_exactly_length",
            "adjacent_path_part_length_sums",
        ):
            return self._path_expansion14(name, values, line)
        if name in (
            "first_sixth_path_parts",
            "second_sixth_path_parts",
            "third_sixth_path_parts",
            "fourth_sixth_path_parts",
            "fifth_sixth_path_parts",
            "sixth_sixth_path_parts",
            "path_parts_not_exactly_length",
            "count_path_parts_not_exactly_length",
            "shortest_path_part_length",
            "longest_path_part_length",
            "adjacent_path_part_length_products",
        ):
            return self._path_expansion15(name, values, line)
        if name in ("current_folder", "home_folder"):
            try:
                return str(
                    Path.cwd()
                    if name == "current_folder"
                    else Path.home()
                )
            except (OSError, RuntimeError) as error:
                raise AslRuntimeError(
                    f"line {line}: {name} のフォルダを"
                    f"確かめられません ({error})"
                ) from None
        if name in (
            "is_valid_file_name",
            "ensure_extension",
            "remove_extension",
            "with_path_stem",
            "expand_home_path",
        ):
            return self._path_expansion5(name, values, line)
        if name in (
            "list_files",
            "list_files_recursive",
            "list_folders",
            "list_regular_files",
            "count_entries",
            "list_hidden_entries",
            "list_symlinks",
            "count_files",
            "count_folders",
            "extension_counts",
            "count_hidden_entries",
            "count_symlinks",
            "total_file_size",
            "list_empty_files",
            "count_empty_files",
            "average_file_size",
            "extension_total_sizes",
            "list_nonempty_files",
            "count_nonempty_files",
            "median_file_size",
            "extension_average_sizes",
        ) and not values:
            path_text = "."
        else:
            path_text = self._require_path(values[0], line, name)
        path = Path(path_text)
        if name in ("file_exists", "folder_exists"):
            # 📁 ファイル（フォルダ）として存在するときだけ true。
            # 反対の種類や壊れたリンクは false（エラーにしない）。
            try:
                return (
                    path.is_file()
                    if name == "file_exists"
                    else path.is_dir()
                )
            except OSError:
                return False
        # 📁 種類を問わない存在確認と種類（Phase 40）。壊れた
        # リンクも「ある」ものとして数え、種類はリンクを先に
        # 見る（削除などリンク自体を対象にする流儀とそろえる）。
        if name == "path_exists":
            try:
                return path.is_symlink() or path.exists()
            except OSError:
                return False
        if name == "path_kind":
            try:
                if path.is_symlink():
                    return "リンク"
                if path.is_file():
                    return "ファイル"
                if path.is_dir():
                    return "フォルダ"
                if path.exists():
                    return "その他"
            except OSError:
                pass
            return "なし"
        if name in ("list_folders", "list_regular_files"):
            return self._list_entries_by_kind(
                name, path, path_text, line
            )
        if name in ("is_readable_path", "is_writable_path"):
            return os.access(
                path,
                os.R_OK if name == "is_readable_path" else os.W_OK,
            )
        if name in ("list_files_with_extension", "count_entries"):
            return self._file_expansion5(name, values, path, path_text, line)
        if name == "is_executable_path":
            if os.name == "nt":
                # 📁 Windows には実行ビットが無く os.access は
                # 常に true になるため、実行できる拡張子で判定する。
                extensions = {
                    item.lower()
                    for item in os.environ.get(
                        "PATHEXT", ".COM;.EXE;.BAT;.CMD"
                    ).split(";")
                }
                return (
                    path.is_file()
                    and _path_suffix(path).lower() in extensions
                )
            return os.access(path, os.X_OK)
        if name == "is_broken_symlink":
            return path.is_symlink() and not path.exists()
        if name in (
            "is_regular_file",
            "is_regular_folder",
            "is_newer_file",
            "is_larger_file",
            "count_hidden_entries",
            "count_symlinks",
            "total_file_size",
        ):
            return self._file_expansion7(
                name, values, path, path_text, line
            )
        if name in (
            "is_older_file",
            "is_smaller_file",
            "list_empty_files",
            "count_empty_files",
            "average_file_size",
            "extension_total_sizes",
        ):
            return self._file_expansion8(
                name, values, path, path_text, line
            )
        if name in (
            "is_same_size_file",
            "is_same_age_file",
            "list_nonempty_files",
            "count_nonempty_files",
            "median_file_size",
        ):
            return self._file_expansion9(
                name, values, path, path_text, line
            )
        if name in (
            "list_larger_files",
            "count_larger_files",
            "extension_average_sizes",
        ):
            return self._file_expansion10(
                name, values, path, path_text, line
            )
        if name in ("list_smaller_files", "count_smaller_files"):
            return self._file_expansion11(
                name, values, path, path_text, line
            )
        if name in (
            "list_files_between_sizes",
            "count_files_between_sizes",
        ):
            return self._file_expansion12(
                name, values, path, path_text, line
            )
        if name in (
            "list_files_at_least_size",
            "count_files_at_least_size",
        ):
            return self._file_expansion13(
                name, values, path, path_text, line
            )
        if name in (
            "list_files_at_most_size",
            "count_files_at_most_size",
            "list_files_exactly_size",
            "count_files_exactly_size",
        ):
            return self._file_expansion14(
                name, values, path, path_text, line
            )
        if name in (
            "list_files_not_exactly_size",
            "count_files_not_exactly_size",
        ):
            return self._file_expansion15(
                name, values, path, path_text, line
            )
        if name in (
            "list_hidden_entries",
            "list_symlinks",
            "count_files",
            "count_folders",
            "extension_counts",
        ):
            return self._file_expansion6(name, path, path_text, line)
        if name in (
            "is_empty_folder",
            "is_empty_file",
            "is_symlink_path",
            "read_link",
            "newest_file",
            "largest_file",
            "oldest_file",
            "smallest_file",
        ):
            return self._file_expansion4(name, path, path_text, line)
        if name == "list_files":
            return self._list_files(path, path_text, line)
        if name == "list_files_recursive":
            return self._list_files_recursive(path, path_text, line)
        if name == "folder_size":
            return self._folder_size(path, path_text, line)
        if name == "touch_file":
            return self._touch_file(path, path_text, line)
        if name == "ensure_folder":
            return self._ensure_folder(path, path_text, line)
        if name == "delete_folder":
            return self._delete_folder(path, path_text, line)
        if name == "file_modified":
            self._require_file(
                path,
                path_text,
                line,
                "更新日時を読めません",
                follow_symlink=True,
            )
            try:
                moment = datetime.datetime.fromtimestamp(
                    path.stat().st_mtime
                )
            except OSError as error:
                raise AslRuntimeError(
                    f"line {line}: "
                    f"{self._file_error('更新日時を読めません', path_text, error)}"
                ) from None
            # 📁 now と同じ「2026-12-23 13:05:09」の形（ローカル時刻）。
            return moment.strftime("%Y-%m-%d %H:%M:%S")
        if name == "make_folder":
            return self._make_folder(path, path_text, line)
        if name == "delete_file":
            self._require_file(path, path_text, line, "削除できません")
            try:
                path.unlink()
            except OSError as error:
                raise AslRuntimeError(
                    f"line {line}: "
                    f"{self._file_error('削除できません', path_text, error)}"
                ) from None
            return path_text
        if name == "file_size":
            self._require_file(
                path, path_text, line, "大きさを読めません",
                follow_symlink=True,
            )
            try:
                return path.stat().st_size
            except OSError as error:
                raise AslRuntimeError(
                    f"line {line}: "
                    f"{self._file_error('大きさを読めません', path_text, error)}"
                ) from None
        if name in ("rename_file", "copy_file"):
            return self._move_or_copy(name, values, path, path_text, line)
        if name in ("read_file", "read_lines"):
            try:
                data = path.read_bytes()
            except OSError as error:
                raise AslRuntimeError(
                    f"line {line}: {self._file_error('読めません', path_text, error)}"
                ) from None
            try:
                text = data.decode("utf-8-sig")
            except UnicodeDecodeError:
                raise AslRuntimeError(
                    f"line {line}: ファイルの文字コードが "
                    f"UTF-8 ではありません: {path_text}"
                ) from None
            # 📁 行単位の読み取りは split_lines と同じ分け方。
            # 最後の改行の後ろに空の行は作らず、空のファイルは
            # 0 行、途中の空行は残す。
            if name == "read_lines":
                return self._split_lines(text)
            return text
        if name in ("write_lines", "append_lines", "append_line"):
            return self._write_lines(name, values, path, path_text, line)
        # 📁 書き込み・追記。内容の型を確かめてから開くので、
        # 型の誤りで既存の内容を消すことはない。write_file は
        # 上書き（無ければ作る）、append_file は末尾へ足す
        # （無ければ作る）。親フォルダは作らない。どちらも
        # 書いた文字列をそのまま返す（文でも式でも使える）。
        text = values[1]
        if not isinstance(text, str):
            raise AslRuntimeError(
                f"line {line}: {name} の内容は文字列で書いてください"
                "（text(値) で文字列にできます）"
            )
        try:
            with path.open("ab" if name == "append_file" else "wb") as file:
                file.write(text.encode("utf-8"))
        except OSError as error:
            raise AslRuntimeError(
                f"line {line}: {self._file_error('書けません', path_text, error)}"
            ) from None
        return text

    # 📁 行単位の書き込み・追記（Phase 34）。1 行は改行を含まない
    # 文字列で、書くときは各行の後ろに LF を付ける（空のリストは
    # 空のファイル）。内容を確かめてから開くので、形の誤りで
    # 既存の内容を消したり足したりすることはない。追記では、
    # 既存の末尾に改行が無ければ区切りの LF を先に足し、前の
    # 行とくっつかないようにする。戻り値は write_file /
    # append_file と同じく書いた値（行のリストは写し）。
    def _write_lines(
        self,
        name: str,
        values: list[object],
        path: Path,
        path_text: str,
        line: int,
    ) -> object:
        if name == "append_line":
            text = values[1]
            if not isinstance(text, str):
                raise AslRuntimeError(
                    f"line {line}: {name} の行は文字列で書いてください"
                    "（text(値) で文字列にできます）"
                )
            lines = [text]
        else:
            raw = values[1]
            if not isinstance(raw, list):
                raise AslRuntimeError(
                    f"line {line}: {name} の行は文字列のリストで"
                    "書いてください"
                )
            lines = []
            for index, item in enumerate(raw):
                if not isinstance(item, str):
                    raise AslRuntimeError(
                        f"line {line}: {name} の {index + 1} 行目は"
                        "文字列で書いてください"
                        "（text(値) で文字列にできます）"
                    )
                lines.append(item)
        for index, item in enumerate(lines):
            if "\n" in item or "\r" in item:
                where = (
                    "行"
                    if name == "append_line"
                    else f"{index + 1} 行目"
                )
                raise AslRuntimeError(
                    f"line {line}: {name} の{where}に改行は"
                    "入れられません"
                    "（行ごとに分けて渡してください）"
                )
        body = "".join(f"{item}\n" for item in lines).encode("utf-8")
        try:
            if name == "write_lines":
                with path.open("wb") as file:
                    file.write(body)
            else:
                with path.open("a+b") as file:
                    if body:
                        file.seek(0, 2)
                        if file.tell() > 0:
                            file.seek(-1, 2)
                            if file.read(1) not in (b"\n", b"\r"):
                                file.write(b"\n")
                        file.write(body)
        except OSError as error:
            raise AslRuntimeError(
                f"line {line}: {self._file_error('書けません', path_text, error)}"
            ) from None
        if name == "append_line":
            return lines[0]
        return list(lines)

    # 📁 フォルダの中身の一覧（Phase 25）。直下の名前だけを
    # 文字コード順に並べて返し、入れ子はたどらない。ファイルも
    # フォルダも含み、隠しファイルも含む。
    def _list_files(
        self, path: Path, path_text: str, line: int
    ) -> list[str]:
        if not path.is_dir():
            if path.is_symlink() or path.exists():
                raise AslRuntimeError(
                    f"line {line}: フォルダではありません: {path_text}"
                )
            raise AslRuntimeError(
                f"line {line}: フォルダが見つかりません: {path_text}"
            )
        try:
            return sorted(entry.name for entry in path.iterdir())
        except OSError as error:
            raise AslRuntimeError(
                f"line {line}: フォルダの一覧を読めません: "
                f"{path_text} ({error})"
            ) from None

    # 📁 フォルダを 1 つ作る（Phase 25）。親フォルダは作らない
    # （write_file と同じ）。すでにフォルダがあればそのまま
    # 成功として扱い、ファイルがあればエラーで止める。
    def _make_folder(
        self, path: Path, path_text: str, line: int
    ) -> str:
        if path.is_dir():
            return path_text
        if path.is_symlink() or path.exists():
            raise AslRuntimeError(
                f"line {line}: フォルダを作れません"
                f"（同じ名前のファイルがあります）: {path_text}"
            )
        try:
            path.mkdir()
        except FileExistsError:
            # 📁 確認と作成の間に別プロセスがフォルダを作った
            # 場合は、すでにフォルダがある形として成功にする。
            if path.is_dir() and not path.is_symlink():
                return path_text
            raise AslRuntimeError(
                f"line {line}: フォルダを作れません"
                f"（同じ名前のファイルがあります）: {path_text}"
            ) from None
        except OSError as error:
            raise AslRuntimeError(
                f"line {line}: "
                f"{self._folder_error(path_text, error)}"
            ) from None
        return path_text

    # 📁 空のファイルを用意する（Phase 40）。無ければ作り、
    # あれば中身を変えずに更新日時だけを今にする。親フォルダは
    # 作らない。フォルダや壊れたリンクはエラーで止める。
    def _touch_file(
        self, path: Path, path_text: str, line: int
    ) -> str:
        if path.is_dir() and not path.is_symlink():
            raise AslRuntimeError(
                f"line {line}: ファイルを用意できません"
                f"（フォルダです）: {path_text}"
            )
        if path.is_symlink() and not path.exists():
            raise AslRuntimeError(
                f"line {line}: ファイルを用意できません"
                f"（リンク先がありません）: {path_text}"
            )
        if path.exists() and not path.is_file():
            raise AslRuntimeError(
                f"line {line}: ファイルを用意できません"
                f"（ファイルではありません）: {path_text}"
            )
        try:
            path.touch(exist_ok=True)
        except OSError as error:
            raise AslRuntimeError(
                f"line {line}: "
                f"{self._file_error('用意できません', path_text, error)}"
            ) from None
        return path_text

    # 📁 フォルダを途中の分まで用意する（Phase 40）。すでに
    # フォルダがあればそのまま成功し、途中にファイルがあれば
    # エラーで止める（make_folder の「親は作らない」と役割を分ける）。
    def _ensure_folder(
        self, path: Path, path_text: str, line: int
    ) -> str:
        if path.is_dir():
            return path_text
        if path.is_symlink() or path.exists():
            raise AslRuntimeError(
                f"line {line}: フォルダを作れません"
                f"（同じ名前のファイルがあります）: {path_text}"
            )
        try:
            path.mkdir(parents=True, exist_ok=True)
        except OSError as error:
            raise AslRuntimeError(
                f"line {line}: "
                f"{self._folder_error(path_text, error)}"
            ) from None
        return path_text

    # 📁 空のフォルダだけを削除する（Phase 40）。中身がある
    # フォルダは消さずにエラーで止める（取り返しがつかない
    # ため）。リンクはリンク先を消さないよう対象にしない。
    def _delete_folder(
        self, path: Path, path_text: str, line: int
    ) -> str:
        if path.is_symlink():
            raise AslRuntimeError(
                f"line {line}: フォルダを削除できません"
                f"（リンクです）: {path_text}"
            )
        if not path.exists():
            raise AslRuntimeError(
                f"line {line}: フォルダが見つかりません: {path_text}"
            )
        if not path.is_dir():
            raise AslRuntimeError(
                f"line {line}: フォルダを削除できません"
                f"（フォルダではありません）: {path_text}"
            )
        try:
            path.rmdir()
        except OSError as error:
            try:
                has_entries = any(path.iterdir())
            except OSError:
                has_entries = False
            if has_entries:
                raise AslRuntimeError(
                    f"line {line}: フォルダを削除できません"
                    f"（中身があります）: {path_text}"
                ) from None
            raise AslRuntimeError(
                f"line {line}: フォルダを削除できません: "
                f"{path_text} ({error})"
            ) from None
        return path_text

    # 📁 入れ子のファイル一覧（Phase 40）。指定フォルダからの
    # 相対パスを文字コード順に並べて返す。隠しファイルも含み、
    # フォルダへのリンクはたどらない（輪にならないため）。
    # 件数は上限まで。
    def _list_files_recursive(
        self, path: Path, path_text: str, line: int
    ) -> list[str]:
        if not path.is_dir():
            if path.is_symlink() or path.exists():
                raise AslRuntimeError(
                    f"line {line}: フォルダではありません: {path_text}"
                )
            raise AslRuntimeError(
                f"line {line}: フォルダが見つかりません: {path_text}"
            )
        found: list[str] = []

        def _fail(error: OSError) -> None:
            raise AslRuntimeError(
                f"line {line}: フォルダの一覧を読めません: "
                f"{path_text} ({error})"
            )

        for folder, subfolders, files in os.walk(
            path, onerror=_fail, followlinks=False
        ):
            subfolders.sort()
            for entry in sorted(files):
                found.append(
                    str(Path(folder, entry).relative_to(path))
                )
                if len(found) > 1000000:
                    raise AslRuntimeError(
                        f"line {line}: list_files_recursive の"
                        "結果が多すぎます（1000000 件まで）"
                    )
        return sorted(found)

    # 📁 フォルダ全体の大きさ（Phase 40）。入れ子のファイルの
    # バイト数の合計で、隠しファイルも含む。リンクはたどらず
    # 数にも入れない（リンク先を二重に数えないため）。
    def _folder_size(
        self, path: Path, path_text: str, line: int
    ) -> int:
        if not path.is_dir():
            if path.is_symlink() or path.exists():
                raise AslRuntimeError(
                    f"line {line}: フォルダではありません: {path_text}"
                )
            raise AslRuntimeError(
                f"line {line}: フォルダが見つかりません: {path_text}"
            )
        total = 0

        def _fail(error: OSError) -> None:
            raise AslRuntimeError(
                f"line {line}: フォルダの大きさを読めません: "
                f"{path_text} ({error})"
            )

        for folder, _subfolders, files in os.walk(
            path, onerror=_fail, followlinks=False
        ):
            for entry in files:
                target = Path(folder, entry)
                if target.is_symlink():
                    continue
                try:
                    total += target.stat().st_size
                except OSError as error:
                    _fail(error)
        return total

    # 📁 拡張子の付け替え（Phase 40）。新しい拡張子は点なしでも
    # 点付きでもよく、空の文字列で拡張子を取り除く。実在は
    # 確かめない。隠しファイルの先頭の点は名前の一部として残す。
    def _replace_extension(
        self, values: list[object], line: int
    ) -> str:
        target = Path(
            self._require_path(values[0], line, "replace_extension")
        )
        extension = values[1]
        if not isinstance(extension, str):
            raise AslRuntimeError(
                f"line {line}: replace_extension の拡張子は"
                "文字列で書いてください"
            )
        extension = extension.removeprefix(".")
        if (
            extension != extension.strip()
            or any(mark in extension for mark in './\\\x00')
        ):
            raise AslRuntimeError(
                f"line {line}: replace_extension の拡張子に"
                "区切りや点や空白は入れられません"
            )
        if not target.name or target.name in (".", ".."):
            raise AslRuntimeError(
                f"line {line}: replace_extension のパスには"
                "名前が必要です"
            )
        # 📁 末尾の点だけの名前は path_stem と同じく点を取り除く。
        stem = target.stem
        if (
            not _path_suffix(target)
            and target.name.endswith(".")
            and target.name not in (".", "..")
        ):
            stem = target.name[:-1]
        new_name = f"{stem}.{extension}" if extension else stem
        parent = str(target.parent)
        if parent == ".":
            return new_name
        return str(Path(parent, new_name))

    # 📁 基準フォルダからの相対パス（Phase 40）。文字列だけを
    # 扱い実在は確かめない。絶対パス同士・相対パス同士だけを
    # 比べ、同じ場所は "." を返す。
    def _relative_path(
        self, values: list[object], line: int
    ) -> str:
        target_text = self._require_path(
            values[0], line, "relative_path"
        )
        start_text = self._require_path(
            values[1], line, "relative_path"
        )
        if self._is_absolute_path_text(
            target_text
        ) != self._is_absolute_path_text(start_text):
            raise AslRuntimeError(
                f"line {line}: relative_path は絶対パス同士か"
                "相対パス同士で書いてください"
            )
        try:
            return os.path.relpath(target_text, start_text)
        except ValueError:
            raise AslRuntimeError(
                f"line {line}: relative_path の 2 つのパスは"
                "比べられません"
            ) from None

    # 📁 パス文字列の分解・比較・整理（Phase 51）。ファイルや
    # フォルダの実在は確かめず、区切りは実行環境の流儀で読む。
    # 比較では "." や ".." を字面のまま整理してから比べるため、
    # リンク先や大文字・小文字の同一視はしない。
    def _path_expansion3(
        self, name: str, values: list[object], line: int
    ) -> object:
        target_text = self._require_path(values[0], line, name)
        target = Path(target_text)
        normalized = os.path.normpath(target_text)
        normalized_path = Path(normalized)
        if name == "path_ancestors":
            if normalized == ".":
                return []
            return [str(parent) for parent in normalized_path.parents]
        if name == "path_depth":
            if normalized == ".":
                return 0
            return len(
                [
                    part
                    for part in normalized_path.parts
                    if part != normalized_path.anchor
                ]
            )
        if name == "path_extensions":
            return [
                suffix.removeprefix(".")
                for suffix in target.suffixes
                if suffix != "."
            ]
        if name == "strip_extensions":
            if not target.name or target.name in (".", ".."):
                return target_text
            stripped = target
            while _path_suffix(stripped):
                stripped = stripped.with_suffix("")
            if (
                stripped.name.endswith(".")
                and stripped.name not in (".", "..")
            ):
                stripped = stripped.with_name(stripped.name[:-1])
            parent = str(stripped.parent)
            return (
                stripped.name
                if parent == "."
                else str(Path(parent, stripped.name))
            )
        if name == "is_relative_path":
            return not self._is_absolute_path_text(target_text)
        if name == "is_hidden_path":
            return any(
                part.startswith(".") and part not in (".", "..")
                for part in target.parts
            )
        if name == "has_extension":
            if len(values) == 1:
                return bool(_path_suffix(target))
            extension = values[1]
            if not isinstance(extension, str):
                raise AslRuntimeError(
                    f"line {line}: has_extension の拡張子は"
                    "文字列で書いてください"
                )
            extension = extension.removeprefix(".")
            if (
                not extension
                or extension != extension.strip()
                or any(mark in extension for mark in './\\\x00')
            ):
                raise AslRuntimeError(
                    f"line {line}: has_extension の拡張子に"
                    "区切りや点や空白は入れられません"
                )
            return _path_suffix(target) == f".{extension}"
        if name in ("is_same_path", "is_path_inside", "common_path"):
            other_text = self._require_path(values[1], line, name)
            other_normalized = os.path.normpath(other_text)
            if name == "common_path":
                if self._is_absolute_path_text(
                    target_text
                ) != self._is_absolute_path_text(other_text):
                    raise AslRuntimeError(
                        f"line {line}: common_path は絶対パス同士か"
                        "相対パス同士で書いてください"
                    )
                try:
                    common = os.path.commonpath(
                        [normalized, other_normalized]
                    )
                except ValueError:
                    raise AslRuntimeError(
                        f"line {line}: common_path の 2 つのパスは"
                        "比べられません"
                    ) from None
                return common or "."
            if self._is_absolute_path_text(
                target_text
            ) != self._is_absolute_path_text(other_text):
                return False
            if name == "is_same_path":
                return normalized == other_normalized
            if normalized == other_normalized:
                return False
            try:
                common = os.path.commonpath(
                    [normalized, other_normalized]
                )
            except ValueError:
                return False
            if other_normalized == ".":
                return not normalized.startswith(".." + os.sep) and (
                    normalized != ".."
                )
            return common == other_normalized
        if name == "with_path_name":
            new_name = values[1]
            if not isinstance(new_name, str):
                raise AslRuntimeError(
                    f"line {line}: with_path_name の名前は"
                    "文字列で書いてください"
                )
            if (
                not new_name.strip()
                or new_name in (".", "..")
                or any(mark in new_name for mark in '/\\\x00')
            ):
                raise AslRuntimeError(
                    f"line {line}: with_path_name の名前に"
                    "区切りは入れられません"
                )
            if not target.name or target.name in (".", ".."):
                raise AslRuntimeError(
                    f"line {line}: with_path_name のパスには"
                    "名前が必要です"
                )
            parent = str(target.parent)
            return (
                new_name
                if parent == "."
                else str(Path(parent, new_name))
            )
        # 📁 add_path_suffix は最後の拡張子の前に付け足す。
        suffix_text = values[1]
        if not isinstance(suffix_text, str):
            raise AslRuntimeError(
                f"line {line}: add_path_suffix の付け足す部分は"
                "文字列で書いてください"
            )
        if not suffix_text or any(
            mark in suffix_text for mark in '/\\\x00'
        ):
            raise AslRuntimeError(
                f"line {line}: add_path_suffix の付け足す部分に"
                "区切りは入れられません"
            )
        if not target.name or target.name in (".", ".."):
            raise AslRuntimeError(
                f"line {line}: add_path_suffix のパスには"
                "名前が必要です"
            )
        stem = target.stem
        extension = _path_suffix(target)
        if (
            not extension
            and target.name.endswith(".")
            and target.name not in (".", "..")
        ):
            stem = target.name[:-1]
        new_name = f"{stem}{suffix_text}{extension}"
        parent = str(target.parent)
        return (
            new_name
            if parent == "."
            else str(Path(parent, new_name))
        )

    # 📁 パス文字列の絶対化・分解・付け替え（Phase 62）。
    # 実在は確かめず、リンク先の解決もしない。absolute_path は
    # 作業フォルダを基準に "." や ".." を字面のまま整理する。
    def _path_expansion4(
        self, name: str, values: list[object], line: int
    ) -> object:
        target_text = self._require_path(values[0], line, name)
        target = Path(target_text)
        if name == "absolute_path":
            if target_text.startswith(("/", "\\")) and not Path(
                target_text
            ).is_absolute():
                # 📁 「/」始まりは OS によらず絶対パスとして
                # 字面のまま整理する（ドライブ文字を付けない）。
                return os.path.normpath(target_text)
            return os.path.abspath(target_text)
        if name == "split_path":
            parent = str(target.parent)
            return ["" if parent == "." else parent, target.name]
        if name == "is_path_root":
            normalized = os.path.normpath(target_text)
            return normalized in ("/", "\\") or (
                bool(target.anchor) and normalized == target.anchor
            )
        if not target.name or target.name in (".", ".."):
            raise AslRuntimeError(
                f"line {line}: {name} のパスには名前が必要です"
            )
        if name == "with_path_folder":
            folder_text = self._require_path(values[1], line, name)
            if os.path.normpath(folder_text) == ".":
                return target.name
            return str(Path(folder_text, target.name))
        # 📁 add_path_prefix は名前の先頭へ付け足す。隠し
        # ファイルの先頭の点は名前の一部として残す。
        prefix_text = values[1]
        if not isinstance(prefix_text, str):
            raise AslRuntimeError(
                f"line {line}: add_path_prefix の付け足す部分は"
                "文字列で書いてください"
            )
        if not prefix_text or any(
            mark in prefix_text for mark in '/\\\x00'
        ):
            raise AslRuntimeError(
                f"line {line}: add_path_prefix の付け足す部分に"
                "区切りは入れられません"
            )
        parent = str(target.parent)
        new_name = f"{prefix_text}{target.name}"
        return (
            new_name
            if parent == "."
            else str(Path(parent, new_name))
        )

    # 📁 種類別の一覧（Phase 62）。直下の名前だけを文字コード順に
    # 返し、リンクはどちらの一覧にも入れない（種類はリンクとして
    # 分ける path_kind の流儀とそろえる）。
    def _list_entries_by_kind(
        self, name: str, path: Path, path_text: str, line: int
    ) -> list[str]:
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
        if name == "list_folders":
            return sorted(
                entry.name
                for entry in entries
                if entry.is_dir() and not entry.is_symlink()
            )
        return sorted(
            entry.name
            for entry in entries
            if entry.is_file() and not entry.is_symlink()
        )

    # 📁 空・リンクの判定と選択（Phase 62）。判定は無いものや
    # 種類の違うものを false とし、エラーにしない。read_link は
    # リンクでなければエラーで止める。newest_file / largest_file は
    # 直下の通常ファイルだけを見て、無ければ none、同点は名前の
    # 小さい方を選ぶ。
    def _file_expansion4(
        self, name: str, path: Path, path_text: str, line: int
    ) -> object:
        if name == "is_symlink_path":
            return path.is_symlink()
        if name == "is_empty_file":
            try:
                return (
                    path.is_file()
                    and not path.is_symlink()
                    and path.stat().st_size == 0
                )
            except OSError:
                return False
        if name == "is_empty_folder":
            if not path.is_dir() or path.is_symlink():
                return False
            try:
                return not any(path.iterdir())
            except OSError:
                return False
        if name == "read_link":
            if not path.is_symlink():
                if path.exists():
                    raise AslRuntimeError(
                        f"line {line}: リンク先を読めません"
                        f"（リンクではありません）: {path_text}"
                    )
                raise AslRuntimeError(
                    f"line {line}: ファイルが見つかりません: {path_text}"
                )
            try:
                return os.readlink(path)
            except OSError as error:
                raise AslRuntimeError(
                    f"line {line}: リンク先を読めません: "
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
            entries = [
                entry
                for entry in path.iterdir()
                if entry.is_file() and not entry.is_symlink()
            ]
        except OSError as error:
            raise AslRuntimeError(
                f"line {line}: フォルダの一覧を読めません: "
                f"{path_text} ({error})"
            ) from None
        if not entries:
            return None
        try:
            if name in ("newest_file", "oldest_file"):
                pick = max if name == "newest_file" else min
                best = pick(entry.stat().st_mtime for entry in entries)
                return min(
                    entry.name
                    for entry in entries
                    if entry.stat().st_mtime == best
                )
            pick_size = max if name == "largest_file" else min
            best_size = pick_size(
                entry.stat().st_size for entry in entries
            )
            return min(
                entry.name
                for entry in entries
                if entry.stat().st_size == best_size
            )
        except OSError as error:
            raise AslRuntimeError(
                f"line {line}: ファイルの情報を読めません: "
                f"{path_text} ({error})"
            ) from None
