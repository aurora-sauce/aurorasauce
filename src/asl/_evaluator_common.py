# 📌 評価器の共通部品
# エラー・変数の置き場・制御の合図・上限や文字表などの定数を置く。
# evaluator.py と各ミックスインモジュールから使う。本文は分割前の
# evaluator.py からそのまま移した。


import re
from pathlib import Path

from .suggestions import KEYWORDS
from .suggestions import suggestion as _suggestion


class AslRuntimeError(RuntimeError):
    """言語の実行エラー。try / rescue で受け止められるのはこれだけ。

    Python の RuntimeError のサブクラスなので、CLI の既存の
    エラー境界（日本語表示＋終了コード 1）はそのまま働く。
    """

    # 📚 エラーの発生源（ファイル名）が確定済みかどうか。
    # import の包み直しで別のファイル名に化けるのを防ぐ。
    source_attributed = False


class InputEndedError(AslRuntimeError):
    """ask の入力が終わっていた（EOF）ことを表す実行エラー。

    ファイル実行では通常の実行エラーとして終了コード 1 になり、
    対話モードではセッションの終了として扱えるよう型を分ける。
    try の中では rescue で受け止めて代わりの処理へ進める。
    """


class Environment:
    """変数の置き場。定義・代入・参照のたびに存在チェックを行う。

    parent がある場合はレシピのローカルスコープで、参照だけが
    親（グローバル）へ抜ける。add と代入は常にこのスコープに
    閉じるので、レシピの中から外の変数は書き換えられない。
    """

    def __init__(self, parent: "Environment | None" = None) -> None:
        self.bindings: dict[str, object] = {}
        self.parent = parent

    def names(self) -> list[str]:
        """💡 このスコープと親で見える変数名を集める。"""
        names = list(self.bindings)
        if self.parent is not None:
            names.extend(self.parent.names())
        return names

    def check_define(self, name: str, line: int) -> None:
        # 🍳 同じスコープでの再宣言だけを弾く。レシピ内で外と同名の
        # 材料を用意するのは、ローカルで隠す形として認める。
        # 右辺を評価する前に呼ぶ（ask の入力を無駄に消費しないため）。
        if name in self.bindings:
            raise AslRuntimeError(
                f"line {line}: 変数 '{name}' はすでに定義されています"
            )

    def define(self, name: str, value: object, line: int) -> None:
        self.check_define(name, line)
        self.bindings[name] = value

    def check_assign(self, name: str, line: int) -> None:
        # 💡 代入先が無い場合は右辺を評価する前に弾く
        # （ask の入力や副作用を無駄にしないため）。
        if name in self.bindings:
            return
        if self.parent is not None and name in self.parent.bindings:
            return
        raise AslRuntimeError(
            f"line {line}: 変数 '{name}' は定義されていません"
            f"{_suggestion(name, [*self.names(), *KEYWORDS])}"
        )

    def assign(self, name: str, value: object, line: int) -> None:
        if name in self.bindings:
            self.bindings[name] = value
            return
        if self.parent is not None and name in self.parent.bindings:
            # 🍳 外にある変数への代入は、ローカルに写しを作って
            # そちらを書き換える。外の値は変わらない。
            self.bindings[name] = value
            return
        raise AslRuntimeError(
            f"line {line}: 変数 '{name}' は定義されていません"
            f"{_suggestion(name, [*self.names(), *KEYWORDS])}"
        )

    def lookup(self, name: str, line: int) -> object:
        if name in self.bindings:
            return self.bindings[name]
        scope = self.parent
        while scope is not None:
            if name in scope.bindings:
                return scope.bindings[name]
            scope = scope.parent
        raise AslRuntimeError(
            f"line {line}: 変数 '{name}' は定義されていません"
            f"{_suggestion(name, [*self.names(), *KEYWORDS])}"
        )


class _BreakSignal(Exception):
    """break で一番内側の繰り返しを抜ける合図。"""

    def __init__(self, line: int) -> None:
        super().__init__()
        self.line = line


class _ContinueSignal(Exception):
    """continue で一番内側の繰り返しの次の回へ進む合図。"""

    def __init__(self, line: int) -> None:
        super().__init__()
        self.line = line


class _ServeSignal(Exception):
    """serve でレシピの実行を終え、値を呼び出し元へ運ぶ合図。"""

    def __init__(self, value: object, line: int) -> None:
        super().__init__()
        self.value = value
        self.line = line


# 🍳 serve のないレシピが「値を返さなかった」ことを表す目印。
_NO_VALUE = object()


# 🔁 while の無限ループへの備え。1 回の while 実行でこの回数を
# 超えたら、条件が変わっていない可能性を知らせる日本語エラーにする
# （try / rescue で受け止められる）。repeat は回数が決まっている
# ため上限は付けない。入れ子の while では内側ごとに数え直す。
_WHILE_LIMIT = 1_000_000


# ⏳ wait の上限。書き間違いで何日も止まらないよう、1 回の待ちは
# 3600 秒（1 時間）までにする。長く待ちたい場合は繰り返しで分ける。
_WAIT_LIMIT = 3600


# 📅 曜日は日本語で返す（月曜始まり）。datetime.weekday() の
# 0（月曜）から 6（日曜）に対応する。
_WEEKDAY_NAMES = (
    "月曜日",
    "火曜日",
    "水曜日",
    "木曜日",
    "金曜日",
    "土曜日",
    "日曜日",
)


# 📅 日付・日時の文字列の形。日付は "2026-12-23"、日時は
# "2026-12-23 13:05:09"（区切りは空白か T）。桁数は固定する。
_DATE_TEXT = re.compile(
    r"(\d{4})-(\d{2})-(\d{2})"
    r"(?:[ T](\d{2}):(\d{2}):(\d{2}))?"
)


# 📅 時刻だけの形（時:分、または時:分:秒）。範囲の確認は
# is_valid_time 側で行う。
_TIME_TEXT = re.compile(r"(\d{2}):(\d{2})(?::(\d{2}))?")


# 🎲 乱数の生成器（SplitMix64）。Python の random に頼らず自前で
# 持つことで、seed で種を固定した並びが Python のバージョンや
# 実行環境によらず同じになる。既定の種は実行のたびに変える。
_MASK64 = (1 << 64) - 1


# 🔢 number が受け付ける形：符号（任意）＋数字＋小数部（任意）。
# 空白は前後だけ許し、指数表記・16 進数・下線入りは受け付けない
# （数値リテラルと同じ見た目にそろえる）。
_NUMBER_TEXT = re.compile(r"[+-]?(?:[0-9]+(?:\.[0-9]*)?|\.[0-9]+)")


# 🧾 format の書式指定（{} の中の : の後ろ）の形：
# [[埋める文字]寄せ方][符号][0][幅][,][.小数点以下の桁数][種類]
# 寄せ方は <（左）・>（右）・^（中央）、種類は f（小数）・
# %（百分率）・d（整数）・s（文字列）で、省略もできる。
_FORMAT_SPEC = re.compile(
    r"(?:(.)?([<>^]))?([+\- ])?(0)?([0-9]*)(,)?"
    r"(?:\.([0-9]+))?([fd%s])?",
    re.DOTALL,
)


# 🧾 format の幅と小数点以下の桁数の上限。書き間違いで巨大な
# 文字列を作らないようにする。
_FORMAT_WIDTH_LIMIT = 1000


_FORMAT_PRECISION_LIMIT = 100


# 🔤 repeat_text と pad_left / pad_right / pad_center の結果の
# 上限。書き間違いで巨大な文字列を作らないようにする。
_TEXT_RESULT_LIMIT = 1_000_000


# 🧺 range_list と repeat_value の結果の上限。書き間違いで
# 巨大なリストを作らないようにする。
_LIST_RESULT_LIMIT = 1_000_000


# 🔎 正規表現（Phase 27）の上限。パターン・対象の文字列・繰り返し
# 回数・結果の件数に歯止めを付け、書き間違いや重すぎるパターンで
# 終わらなくならないようにする。置換結果は文字列の上限と同じ。
_PATTERN_LIMIT = 500


_PATTERN_TEXT_LIMIT = 100_000


_PATTERN_REPEAT_LIMIT = 1000


_PATTERN_RESULT_LIMIT = 100_000


# 🔐 ハッシュと符号化（Phase 28）の上限。入力と結果のどちらも
# 文字列の上限までに抑える（符号化で長くなる分も含める）。
_ENCODING_LIMIT = _TEXT_RESULT_LIMIT


# 🔐 Base58 は全体を 1 つの数として変換するため、巨大な入力で
# 終わらなくならないよう対象のバイト列に上限を付ける。
_BASE58_LIMIT = 4096


_BASE58_ALPHABET = (
    "123456789ABCDEFGHJKLMNPQRSTUVWXYZ"
    "abcdefghijkmnopqrstuvwxyz"
)


_Z85_ALPHABET = (
    "0123456789abcdefghijklmnopqrstuvwxyz"
    "ABCDEFGHIJKLMNOPQRSTUVWXYZ.-:+=^!/*?&<>()[]{}@%$#"
)


# 🔐 Base45 は QR コード向けの 45 文字で、空白も文字の 1 つ。
# Base62 は数字・大文字・小文字だけを使う。
_BASE45_ALPHABET = (
    "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ $%*+-./:"
)


_BASE62_ALPHABET = (
    "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ"
    "abcdefghijklmnopqrstuvwxyz"
)


# 🔐 Crockford Base32 は見間違えやすい I・L・O・U を除いた
# 32 文字で、埋めの = は付けない。Base36 は数字と小文字だけ。
_BASE32_CROCKFORD_ALPHABET = "0123456789ABCDEFGHJKMNPQRSTVWXYZ"


_BASE36_ALPHABET = "0123456789abcdefghijklmnopqrstuvwxyz"


_BASE91_ALPHABET = (
    "ABCDEFGHIJKLMNOPQRSTUVWXYZ"
    "abcdefghijklmnopqrstuvwxyz"
    "0123456789"
    "!#$%&()*+,./:;<=>?@[]^_`{|}~\""
)


# 🔐 xxencode は記号・数字・英字の 64 文字で、行頭の長さも
# 同じ文字表で書く。
_XX_ALPHABET = (
    "+-0123456789"
    "ABCDEFGHIJKLMNOPQRSTUVWXYZ"
    "abcdefghijklmnopqrstuvwxyz"
)


# 🔐 encode_url でそのまま残す文字（URL の予約されていない文字）。
# それ以外は UTF-8 のバイトごとに %XX の形にする。
_URL_SAFE = frozenset(
    "ABCDEFGHIJKLMNOPQRSTUVWXYZ"
    "abcdefghijklmnopqrstuvwxyz"
    "0123456789-_.~"
)


def _path_suffix(path: Path) -> str:
    # 📁 Python 3.14 では「memo.」の suffix が「.」になるため、
    # 末尾の点だけの場合は拡張子なしとしてそろえる。
    suffix = path.suffix
    return "" if suffix == "." else suffix


def _is_number(value: object) -> bool:
    # 🔧 bool は数値として数えない（True を 1 として計算させない）。
    return isinstance(value, (int, float)) and not isinstance(value, bool)
