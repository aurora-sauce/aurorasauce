# 🔤 文字列の部品
# Evaluator のミックスインとして使う。単体では使わない。
# メソッド本文は分割前の evaluator.py からそのまま移した。


import unicodedata


class _StringMixin:
    """🔤 文字列の部品。Evaluator のミックスインとして使う。"""

    @staticmethod
    def _case_words(text: str) -> list[str]:
        # 🔤 識別子形式への変換で使う単語分け。文字と十進数字
        # 以外は区切りとし、大文字で始まる単語の境目でも分ける
        # （eggMilk は egg と Milk、HTTPServer は HTTP と
        # Server）。数字は前後の単語に付けたままにする。
        words: list[str] = []
        current: list[str] = []
        for index, char in enumerate(text):
            category = unicodedata.category(char)
            if not (category.startswith("L") or category == "Nd"):
                if current:
                    words.append("".join(current))
                    current = []
                continue
            if current and category.startswith("Lu"):
                previous = current[-1]
                following = text[index + 1 : index + 2]
                if (
                    unicodedata.category(previous).startswith("Ll")
                    or unicodedata.category(previous) == "Nd"
                    or (
                        unicodedata.category(previous).startswith("Lu")
                        and following
                        and unicodedata.category(following).startswith(
                            "Ll"
                        )
                    )
                ):
                    words.append("".join(current))
                    current = []
            current.append(char)
        if current:
            words.append("".join(current))
        return words

    @staticmethod
    def _split_lines(text: str) -> list[str]:
        # 🔤 改行は LF / CRLF / CR のどれでも行の区切りにする。
        # 最後の改行の後ろに空の行は作らず、空の文字列は
        # 0 行として扱う。途中の空行はそのまま残す。
        if not text:
            return []
        normalized = text.replace("\r\n", "\n").replace("\r", "\n")
        lines = normalized.split("\n")
        if normalized.endswith("\n"):
            lines.pop()
        return lines

    @classmethod
    def _dedent_lines(cls, text: str) -> str:
        # 🔤 空でない行に共通する先頭の空白（半角空白・タブ・
        # 全角空白）を取り除く。空白だけの行は空の行にする。
        # 改行は LF にそろえ、最後の改行は付けない
        # （split_lines と同じ分け方）。空の文字列はそのまま。
        lines = cls._split_lines(text)
        indents = []
        for entry in lines:
            if not entry.strip():
                continue
            stripped = entry.lstrip(" \t　")
            indents.append(entry[: len(entry) - len(stripped)])
        common = ""
        if indents:
            common = indents[0]
            for indent in indents[1:]:
                while not indent.startswith(common):
                    common = common[:-1]
        return "\n".join(
            entry[len(common) :] if entry.strip() else ""
            for entry in lines
        )

    @classmethod
    def _wrap_text(cls, text: str, width: int) -> list[str]:
        # 🔤 折り返しは行のリストで返す。幅は表示幅ではなく
        # 文字数で数える。元の改行は段落の区切りとして保ち
        # （空行は空の行のまま）、段落の中では空白の連続を
        # 半角空白 1 つにそろえて単語の境目で折る。幅より
        # 長い単語（空白の無い日本語の文など）は文字の境目で
        # 切り、最後の切れ端には次の単語を続けられる。
        wrapped: list[str] = []
        for paragraph in cls._split_lines(text):
            words = paragraph.split()
            if not words:
                wrapped.append("")
                continue
            current = ""
            for word in words:
                while len(word) > width:
                    if current:
                        wrapped.append(current)
                        current = ""
                    wrapped.append(word[:width])
                    word = word[width:]
                if not current:
                    current = word
                elif len(current) + 1 + len(word) <= width:
                    current = f"{current} {word}"
                else:
                    wrapped.append(current)
                    current = word
            if current:
                wrapped.append(current)
        return wrapped

    @staticmethod
    def _find_any_matches(
        text: str, candidates: list[str]
    ) -> list[tuple[int, str]]:
        # 🔤 左から重ならないように探し、同じ位置では
        # 一番長い候補を優先する。
        matches: list[tuple[int, str]] = []
        index = 0
        while index < len(text):
            matched = [
                candidate
                for candidate in candidates
                if text.startswith(candidate, index)
            ]
            if not matched:
                index += 1
                continue
            candidate = max(matched, key=len)
            matches.append((index, candidate))
            index += len(candidate)
        return matches
