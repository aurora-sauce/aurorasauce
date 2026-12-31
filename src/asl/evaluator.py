# ⚙️ 評価器（Evaluator）
# AST を実行する。変数は Environment（名前→値の辞書）に保持し、
# say は「AURORA: 値」の形で標準出力に書く。
# レシピ（関数）は名前→定義の辞書に保持し、呼び出しのたびに
# ローカルの Environment を作る。ローカルからグローバルは読めるが、
# レシピ内の add / 代入はローカルに閉じる（外は書き換えない）。
# 値の型は数値（int / float を区別しない）・文字列・真偽値・リスト・
# 辞書の 5 種。リストと辞書は参照で受け渡し、代入・引数・戻り値で
# 写しは作らない（書き換えは同じ値を見る全員に届く）。
# Python の bool は int のサブクラスなので、数値として扱う箇所では
# 必ず先に bool を弾く。誤りは行番号付きの日本語の実行エラー。
# 文字列操作と変換も組み込みレシピとして呼ぶ（Phase 5）。文字列は
# 書き換えられない値で、添字では 1 文字を取り出すだけにする。
# 辞書（Phase 6）のキーは文字列だけで、基本操作も組み込みレシピ。
# エラー処理（Phase 7）の try / rescue が受け止めるのは、言語の
# 実行エラー（AslRuntimeError）だけ。構文エラー・Ctrl-C・深すぎる
# 再帰・内部の不具合は受け止めず、そのまま外へ出す。
# 条件繰り返し（Phase 8）の while は条件が成り立つ間繰り返し、
# break / continue は一番内側の繰り返しだけに効く。無限ループへの
# 備えとして、while 1 回の実行は上限回数で日本語エラーにする。
# 数値まわり（Phase 9）の丸め・絶対値・最大最小・平方根・累乗・
# 乱数も組み込みレシピとして呼ぶ。乱数は種（seed）を固定すれば
# 同じ並びを再現でき、余りは % 演算子で求める。
# ファイル分割（Phase 10）の import は、別ファイルの文を書いた
# 場所でそのまま実行する。同じファイルの二重取り込みは 1 回だけに
# し、循環取り込みは日本語エラーにする。取り込んだファイルで
# 起きたエラーは「ファイル名:行番号:」の形で場所を示す。
# 日付・時刻（Phase 11）は新しい値の型を作らず、文字列で表す
# （日付は "2026-12-23"、日時は "2026-12-23 13:05:09"）。
# 現在時刻の取得先は評価器へ差し込めるので、テストでは固定できる。
# ファイルの読み書き（Phase 12）も組み込みレシピとして呼ぶ。
# 相対パスは作業フォルダを基準にし（コードの取り込みである
# import とは基準が違う）、内容は UTF-8 の文字列として扱う。
# 改行の変換はせず、書いた内容をそのまま読み戻せる。
# JSON の読み書き（Phase 13）も組み込みレシピとして呼ぶ。
# 辞書・リスト・文字列・数値・真偽値はそのまま行き来でき、
# 言語に無い null は日本語エラーにする（黙って別の値にしない）。
# リスト操作の拡充（Phase 14）の並び替え・逆順・検索・合計・
# 平均も組み込みレシピとして呼ぶ。push / pop と違い、元の
# リストは変えずに新しいリストや値を返す。
# コマンドライン引数（Phase 15）は args() で文字列のリストとして
# 受け取る。呼び出すたびに新しいリストを返すので、受け取った
# リストを書き換えても次に受け取る引数は変わらない。
# 環境変数（Phase 16）は env("名前") で文字列として読み取るだけ
# （書き換えはしない）。無ければ空の文字列、2 つ目の引数で既定値
# を渡せる。あるかどうかは has_env("名前") で確かめる。読み取り
# 先は評価器へ差し込めるので、テストでは固定できる。
# 時間待ち（Phase 17）は wait(秒数) で指定した秒数だけ待つ。
# 0 秒から 3600 秒（1 時間）までで、小数も書ける。待っている
# 間の Ctrl-C はそのまま中断として外へ出す（try / rescue では
# 受け止めない）。待つ処理は評価器へ差し込めるので、テストでは
# 実際に待たずに検証できる。
# 型の確認（Phase 18）は type_of(値) で型名を文字列で返し、
# is_number(値) などの判定も組み込みレシピとして呼ぶ。数値は
# 整数と小数を区別しない型のまま、is_integer / is_decimal で
# 値が整数か小数かだけを確かめられる。
# 文字列の整形（Phase 19）は format(書式, 値...) で書式文字列の
# {} に値を埋め込む。{0} の位置指定や {:.2f} のような小数点以下
# の桁数、幅・寄せ・符号・桁区切り・百分率も書ける。書式の
# 誤りは行番号付きの日本語エラーにする。
# 文字列の拡充（Phase 24）の繰り返し・左右と中央への埋め・行への
# 分割も組み込みレシピとして呼ぶ。幅は表示幅ではなく文字数で
# 数え、繰り返しと埋めの結果は上限文字数までに抑える。
# ファイル操作の拡充（Phase 25）の一覧・フォルダ作成・削除・
# 名前変更・複写・大きさも組み込みレシピとして呼ぶ。上書きや
# フォルダの削除のような取り返しのつかない操作は、行番号付きの
# 日本語エラーで止める（黙って消したり上書きしたりしない）。
# CSV の読み書き（Phase 26）も組み込みレシピとして呼ぶ。行の
# リストと、見出し行を使う辞書のリストの 2 形式を用意し、読んだ
# 値はすべて文字列にする（数として使うときは number で変換）。
# 正規表現（Phase 27）も組み込みレシピとして呼ぶ。一致確認・
# 取り出し・置換・分割を用意し、終わらなくなるほど重いパターン
# （繰り返すグループの中の繰り返しや選択肢、後方参照、先読み・
# 後読みなど）は行番号付きの日本語エラーで止める。
# ハッシュと符号化（Phase 28）も組み込みレシピとして呼ぶ。
# 文字列を UTF-8 のバイト列として扱い、ハッシュは小文字の
# 16 進数、符号化は Base64・16 進数・URL の形で返す。
# どれも暗号化ではない（符号化は誰でも戻せる）。
# 乱数と種の拡充（Phase 29）も組み込みレシピとして呼ぶ。
# 小数の乱数と、リストからの選択・抽出・並び替えを用意し、
# 種は整数のほか文字列でも固定できる。どれも既存の random /
# seed と同じ生成器の並びを使い、種を固定すれば再現できる。
# 辞書とリストの拡充（Phase 30）も組み込みレシピとして呼ぶ。
# 辞書の結合・絞り込み・組への変換と、リストの切り取り・
# 平ら化・分割・対応付けを用意し、どれも元の値は変えずに
# 新しい辞書・リストや値を返す（中身は参照で受け渡す）。
# 文字列の拡充 2（Phase 33）も組み込みレシピとして呼ぶ。
# 先頭・末尾の確認、出現回数と位置、先頭からの切り取り、
# 単語への分割、指定した文字数への折り返しを用意する。
# 文字数は表示幅ではなく count と同じ数え方にする。
# 数値の拡充 2（Phase 35）も組み込みレシピとして呼ぶ。
# 切り捨て除算・符号・範囲への収めと確認・線形補間と
# 範囲の変換・最大公約数と最小公倍数・偶奇・桁数を
# 指定した丸めを用意する。
# 日付と時刻の拡充 2（Phase 39）も組み込みレシピとして
# 呼ぶ。曜日の短縮・平日判定、年内の位置、週・年の初めと
# 終わり、期間の長さと日本語表記、営業日の加減を用意する。
# 乱数の拡充 2（Phase 45）も組み込みレシピとして呼ぶ。
# 重み付き・復元ありの抽選、確率判定、正規・三角・指数・
# ポアソン・二項・幾何の分布、サイコロ、宝くじ式の抽選、
# ランダムウォークを用意し、種を固定すれば再現できる。
# データ形式の拡充 2（Phase 52）も組み込みレシピとして呼ぶ。
# JSON Lines の検証、キーを並び替えた JSON、JSON と CSV の
# 相互変換、クエリ文字列、キーと値の行、Markdown 表を用意する。
# 正規表現の拡充 2（Phase 53）も組み込みレシピとして呼ぶ。
# 先頭・末尾と空文字列への一致、位置を指定した抽出、グループや
# 行の抽出、最後の一致とグループだけの置換、マスクを用意する。
# 符号化とハッシュの拡充 2（Phase 54）も組み込みレシピとして
# 呼ぶ。SHA-224 / SHA3、Base32、Base64 の標準形と URL 用の
# 相互変換、空白を + にする URL 符号化、チェックサムと
# 方式を指定したハッシュの照合を用意する。
# 乱数の拡充 3（Phase 56）も組み込みレシピとして呼ぶ。
# 重み付きの複数抽選と重複なし抽出、グループ分け、元の位置に
# 残らない並び替え、位置の順列、対数正規・ベータ・ガンマ・
# ワイブル・コーシー・ラプラス・負の二項・超幾何の分布を
# 用意し、種を固定すれば再現できる。
# 📌 ファイル分割（構成最適化）
# 組み込みレシピの実装は担当ごとのミックスインモジュール
# （_evaluator_*.py）へ移し、このファイルには実行の本体と
# 公開名（Evaluator / AslRuntimeError / InputEndedError /
# Environment）の再公開を残す。メソッド本文は分割前から
# 変えていない。

import datetime
import math
import os
import re
import secrets
import time
from collections.abc import Callable, Iterable, Mapping
from decimal import ROUND_HALF_UP, Decimal, localcontext
from pathlib import Path

from ._evaluator_arity import _BUILTIN_ARITY  # noqa: F401
from ._evaluator_builtin import _BuiltinMixin
from ._evaluator_builtin_groups import (  # noqa: F401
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
from ._evaluator_collection import _CollectionMixin
from ._evaluator_common import (  # noqa: F401
    _BASE32_CROCKFORD_ALPHABET,
    _BASE36_ALPHABET,
    _BASE45_ALPHABET,
    _BASE58_ALPHABET,
    _BASE58_LIMIT,
    _BASE62_ALPHABET,
    _BASE91_ALPHABET,
    _DATE_TEXT,
    _ENCODING_LIMIT,
    _FORMAT_PRECISION_LIMIT,
    _FORMAT_SPEC,
    _FORMAT_WIDTH_LIMIT,
    _LIST_RESULT_LIMIT,
    _MASK64,
    _NO_VALUE,
    _NUMBER_TEXT,
    _PATTERN_LIMIT,
    _PATTERN_REPEAT_LIMIT,
    _PATTERN_RESULT_LIMIT,
    _PATTERN_TEXT_LIMIT,
    _TEXT_RESULT_LIMIT,
    _TIME_TEXT,
    _URL_SAFE,
    _WAIT_LIMIT,
    _WEEKDAY_NAMES,
    _WHILE_LIMIT,
    _XX_ALPHABET,
    _Z85_ALPHABET,
    AslRuntimeError,
    Environment,
    InputEndedError,
    _BreakSignal,
    _ContinueSignal,
    _is_number,
    _path_suffix,
    _ServeSignal,
)
from ._evaluator_data_format import _DataFormatMixin
from ._evaluator_date import _DateMixin
from ._evaluator_dict import _DictMixin
from ._evaluator_dict_expansion import _DictExpansionMixin
from ._evaluator_encoding import _EncodingMixin
from ._evaluator_file import _FileMixin
from ._evaluator_file_expansion import _FileExpansionMixin
from ._evaluator_json_csv import _JsonCsvMixin
from ._evaluator_list import _ListMixin
from ._evaluator_list_expansion import _ListExpansionMixin
from ._evaluator_numeric import _NumericMixin
from ._evaluator_numeric_expansion import _NumericExpansionMixin
from ._evaluator_pattern import _PatternMixin
from ._evaluator_random import _RandomMixin
from ._evaluator_random_distribution import _RandomDistributionMixin
from ._evaluator_statistics import _StatisticsMixin
from ._evaluator_statistics_calc import _StatisticsCalcMixin
from ._evaluator_string import _StringMixin
from .ast import (
    AddStatement,
    AskExpr,
    AssignStatement,
    BinaryExpr,
    BoolLiteral,
    BreakStatement,
    CallExpr,
    CallStatement,
    ContinueStatement,
    DictLiteral,
    ExprStatement,
    Identifier,
    IfStatement,
    ImportStatement,
    IndexAssignStatement,
    IndexExpr,
    ListLiteral,
    NumberLiteral,
    RecipeDef,
    RepeatStatement,
    SayStatement,
    ServeStatement,
    StringLiteral,
    TryStatement,
    WhileStatement,
)
from .lexer import Lexer
from .parser import Parser
from .suggestions import KEYWORDS
from .suggestions import suggestion as _suggestion


# ⚙️ 評価器の本体。組み込みレシピはミックスイン側にあり、
# ここでは文の実行・レシピ呼び出し・値の評価を持つ。
class Evaluator(
    _BuiltinMixin,
    _ListMixin,
    _StatisticsMixin,
    _StatisticsCalcMixin,
    _CollectionMixin,
    _ListExpansionMixin,
    _DictMixin,
    _DictExpansionMixin,
    _JsonCsvMixin,
    _DataFormatMixin,
    _PatternMixin,
    _EncodingMixin,
    _FileMixin,
    _FileExpansionMixin,
    _DateMixin,
    _RandomMixin,
    _RandomDistributionMixin,
    _NumericMixin,
    _NumericExpansionMixin,
    _StringMixin,
):
    def __init__(
        self,
        input_fn: Callable[[str], str] | None = None,
        seed: int | None = None,
        source_path: str | Path | None = None,
        clock: Callable[[], datetime.datetime] | None = None,
        arguments: Iterable[str] | None = None,
        environ: Mapping[str, str] | None = None,
        sleeper: Callable[[float], None] | None = None,
    ) -> None:
        # 💬 ask の入力先。既定は組み込み input で、テストでは
        # 固定の入力を返す関数を差し込める。
        self._input = input if input_fn is None else input_fn
        # 📅 現在時刻の取得先。既定は実行環境のローカル時刻で、
        # テストでは固定の時刻を返す関数を差し込める。
        self._clock = datetime.datetime.now if clock is None else clock
        # ⌨️ コマンドライン引数。asl run のファイル名の後ろ（対話
        # モードでは asl repl の後ろ）に書かれた文字列の並びで、
        # args() がリストとして返す。渡されなければ空のリスト。
        # 外で書き換えられても影響しないよう写しを持つ。
        self._arguments = [] if arguments is None else list(arguments)
        # 🌡️ 環境変数の読み取り先。渡されなければ実行環境の
        # 環境変数をそのつど読む。テストでは固定の辞書を差し込める
        # （写しを持つので、外で書き換えても届かない）。読み取り
        # 専用で、プログラムから書き換える手段は用意しない。
        self._environ = None if environ is None else dict(environ)
        # ⏳ 待つ処理。既定は time.sleep で、テストでは実際に
        # 待たない関数を差し込める。Ctrl-C（KeyboardInterrupt）は
        # そのまま外へ出し、try / rescue では受け止めない。
        self._sleeper = time.sleep if sleeper is None else sleeper
        # 🎲 乱数の状態。種を渡せば並びを固定でき、渡さなければ
        # 実行のたびに違う並びになる。対話モードではセッションの
        # 間ずっと同じ評価器を使うので、並びはそのまま続く。
        self._random_state = (
            secrets.randbits(64) if seed is None else seed & _MASK64
        )
        self.env = Environment()
        # 🍳 レシピは変数とは別の名前空間に置く。同名の変数と
        # レシピがあっても、名前だけなら変数、() 付きならレシピ。
        self.recipes: dict[str, RecipeDef] = {}
        # 📚 取り込みの管理。実行中のファイルの並び（循環の検出）、
        # 取り込み済みのファイル（二重取り込みの防止）、相対パスの
        # 基準になるフォルダ、エラー表示用のファイル名を持つ。
        # 対話モードでは基準はその時点の作業フォルダにする。
        main_path = (
            None if source_path is None else Path(source_path).resolve()
        )
        self._import_stack: list[tuple[Path, tuple]] = (
            []
            if main_path is None
            else [(main_path, self._file_identity(main_path))]
        )
        self._imported: set[tuple] = set()
        self._dir_stack: list[Path] = (
            [] if main_path is None else [main_path.parent]
        )
        self._source_stack: list[str | None] = [None]
        # 📚 レシピがどのファイルで定義されたか。呼び出し時に起きた
        # エラーの場所表示に使う（本体のファイルは None）。
        self._recipe_sources: dict[str, str | None] = {}

    def evaluate(self, statements: list[object]) -> None:
        try:
            self._execute_all(statements, self.env)
        except (_BreakSignal, _ContinueSignal) as signal:
            # 🔁 Parser が弾く形だが、AST を直接渡された場合も
            # 日本語の実行エラーにする。
            raise AslRuntimeError(
                f"line {signal.line}: break / continue は繰り返し"
                "（repeat / while）の中で使ってください"
            ) from None
        except _ServeSignal as signal:
            # 🍳 Parser が弾く形だが、AST を直接渡された場合も
            # 日本語の実行エラーにする。
            raise AslRuntimeError(
                f"line {signal.line}: serve はレシピの中で使ってください"
            ) from None

    def _execute_all(
        self, statements: list[object], env: Environment
    ) -> None:
        for statement in statements:
            self._execute(statement, env)

    def _execute(self, statement: object, env: Environment) -> None:
        if isinstance(statement, SayStatement):
            value = self._value(statement.expression, env)
            print(f"AURORA: {self._display(value)}")
            return
        if isinstance(statement, AddStatement):
            env.check_define(statement.name, statement.line)
            env.define(
                statement.name,
                self._value(statement.expression, env),
                statement.line,
            )
            return
        if isinstance(statement, AssignStatement):
            env.check_assign(statement.name, statement.line)
            env.assign(
                statement.name,
                self._value(statement.expression, env),
                statement.line,
            )
            return
        if isinstance(statement, IndexAssignStatement):
            target = self._value(statement.target, env)
            index = self._checked_index(
                target,
                statement.index,
                env,
                statement.line,
                for_assign=True,
            )
            if isinstance(target, str):
                # 🔤 文字列は書き換えられない。位置の確認の後・右辺の
                # 評価の前に弾く（ask の入力を無駄に消費しないため）。
                raise AslRuntimeError(
                    f"line {statement.line}: "
                    "文字列の文字は書き換えられません"
                    "（replace で新しい文字列を作ってください）"
                )
            # 🧺 位置が正しいと分かってから値を評価する
            # （ask の入力を無駄に消費しないため）。辞書は無いキーへの
            # 代入で新しい組が増え、あるキーでは値だけが変わる。
            assert isinstance(target, (list, dict))
            value = self._value(statement.expression, env)
            if isinstance(target, list) and not (
                isinstance(index, int) and 0 <= index < len(target)
            ):
                # 🧺 右辺の評価中の副作用でリストが縮んだ場合。
                # 確認済みの添字が無効になっているので日本語エラーにする。
                raise AslRuntimeError(
                    f"line {statement.line}: 添字 {index} は範囲外です"
                    f"（要素は {len(target)} 個です）"
                )
            target[index] = value
            return
        if isinstance(statement, IfStatement):
            self._execute_if(statement, env)
            return
        if isinstance(statement, RepeatStatement):
            self._execute_repeat(statement, env)
            return
        if isinstance(statement, RecipeDef):
            self._define_recipe(statement)
            return
        if isinstance(statement, ImportStatement):
            self._execute_import(statement, env)
            return
        if isinstance(statement, CallStatement):
            # 🍳 呼び出し文では戻り値を使わない（serve が無くてもよい）。
            self._call(statement.call, env)
            return
        if isinstance(statement, ExprStatement):
            # 💬 対話モードの式文は値をそのまま表示する。呼び出し
            # だけの場合は serve が無ければ何も表示しない。
            if isinstance(statement.expression, CallExpr):
                value = self._call(statement.expression, env)
                if value is not _NO_VALUE:
                    print(self._display(value))
                return
            value = self._value(statement.expression, env)
            print(self._display(value))
            return
        if isinstance(statement, TryStatement):
            self._execute_try(statement, env)
            return
        if isinstance(statement, WhileStatement):
            self._execute_while(statement, env)
            return
        if isinstance(statement, BreakStatement):
            raise _BreakSignal(statement.line)
        if isinstance(statement, ContinueStatement):
            raise _ContinueSignal(statement.line)
        if isinstance(statement, ServeStatement):
            raise _ServeSignal(
                self._value(statement.expression, env), statement.line
            )

        raise RuntimeError("unknown AST node")

    def _execute_try(
        self, statement: TryStatement, env: Environment
    ) -> None:
        try:
            self._execute_all(statement.body, env)
        except AslRuntimeError as error:
            # 🛟 受け止めるのは言語の実行エラーだけ。serve / break /
            # continue の合図・構文エラー・Ctrl-C・深すぎる再帰は
            # ここを通らず、そのまま外へ進む。エラーまでに実行された
            # 文の効果は残り、rescue の後は次の文へ進む。
            self._execute_rescue(statement, env, error)

    def _execute_rescue(
        self,
        statement: TryStatement,
        env: Environment,
        error: AslRuntimeError,
    ) -> None:
        name = statement.error_name
        if name is None:
            self._execute_all(statement.rescue_body, env)
            return
        # 🛟 エラーメッセージは rescue の中だけ、その名前で読める。
        # 同名の変数があっても一時的に隠し、終わったら元へ戻す
        # （rescue の中でその名前へ代入しても外へは残らない）。
        had_value = name in env.bindings
        previous = env.bindings.get(name)
        env.bindings[name] = str(error)
        try:
            self._execute_all(statement.rescue_body, env)
        finally:
            if had_value:
                env.bindings[name] = previous
            else:
                env.bindings.pop(name, None)

    def _execute_import(
        self, statement: ImportStatement, env: Environment
    ) -> None:
        line = statement.line
        if not statement.path.strip():
            raise AslRuntimeError(
                f"line {line}: import のファイル名は空にできません"
            )
        if "\x00" in statement.path:
            raise AslRuntimeError(
                f"line {line}: import のパスに使えない文字が"
                "含まれています"
            )
        candidate = Path(statement.path)
        if not _path_suffix(candidate) and candidate.name not in ("", ".", ".."):
            # 📚 拡張子を省略したら .asl を補う。ルートや
            # 「.」「..」はファイル名が無いので補わず、後の
            # ディレクトリ判定で日本語エラーにする。
            candidate = candidate.with_suffix(".asl")
        base = self._dir_stack[-1] if self._dir_stack else Path.cwd()
        resolved = (
            candidate if candidate.is_absolute() else base / candidate
        ).resolve()
        identity = self._file_identity(resolved)
        if identity in self._imported:
            # 📚 同じファイルは 1 回だけ取り込む（2 回目は何もしない）。
            # ハードリンクや大文字小文字違いの表記でも実体で見る。
            return
        if identity in [item[1] for item in self._import_stack]:
            chain = " → ".join(
                [path.name for path, _ in self._import_stack]
                + [resolved.name]
            )
            raise AslRuntimeError(
                f"line {line}: ファイルの取り込みが循環しています"
                f"（{chain}）"
            )
        if resolved.is_dir():
            # 📚 Windows ではディレクトリの読み込みが
            # PermissionError になるため、先に判定する。
            raise AslRuntimeError(
                f"line {line}: 取り込めません"
                f"（ディレクトリです）: {statement.path}"
            )
        try:
            # 📚 BOM 付き（Windows のメモ帳など）でも読めるよう
            # utf-8-sig で開く（BOM が無ければ通常の UTF-8）。
            source = resolved.read_text(encoding="utf-8-sig")
        except FileNotFoundError:
            raise AslRuntimeError(
                f"line {line}: 取り込むファイルが見つかりません: "
                f"{statement.path}"
            ) from None
        except IsADirectoryError:
            raise AslRuntimeError(
                f"line {line}: 取り込めません"
                f"（ディレクトリです）: {statement.path}"
            ) from None
        except UnicodeDecodeError:
            raise AslRuntimeError(
                f"line {line}: 取り込むファイルの文字コードが "
                f"UTF-8 ではありません: {statement.path}"
            ) from None
        except OSError as error:
            raise AslRuntimeError(
                f"line {line}: 取り込むファイルを開けません: "
                f"{statement.path} ({error})"
            ) from None
        display = self._display_path(resolved)
        try:
            program = Parser(Lexer(source).tokenize()).parse()
        except SyntaxError as error:
            # 📚 取り込んだファイルの構文エラーは、どのファイルの
            # 何行目か分かる形にする（try では受け止められない）。
            raise SyntaxError(
                self._with_source(str(error), display)
            ) from None
        self._import_stack.append((resolved, identity))
        self._dir_stack.append(resolved.parent)
        self._source_stack.append(display)
        # 📚 失敗したら、途中まで定義された変数・レシピと
        # 入れ子で取り込み済みになった記録を戻す。直してから
        # もう一度取り込めるようにするため（リストの中身への
        # 書き換えのような参照先の変更までは戻せない）。
        saved_bindings = dict(env.bindings)
        saved_recipes = dict(self.recipes)
        saved_sources = dict(self._recipe_sources)
        saved_imported = set(self._imported)
        try:
            self._execute_all(program, env)
        except AslRuntimeError as error:
            env.bindings.clear()
            env.bindings.update(saved_bindings)
            self.recipes.clear()
            self.recipes.update(saved_recipes)
            self._recipe_sources.clear()
            self._recipe_sources.update(saved_sources)
            self._imported.clear()
            self._imported.update(saved_imported)
            # 📚 実行エラーもファイル名付きにする。入力終了などの
            # 種類は保つ（対話モードの終了判定に使うため）。
            # すでに発生源が確定しているエラー（本体定義レシピの
            # 中で起きたものなど）は上書きしない。
            if error.source_attributed:
                raise
            wrapped = type(error)(
                self._with_source(str(error), display)
            )
            wrapped.source_attributed = True
            raise wrapped from None
        except BaseException:
            env.bindings.clear()
            env.bindings.update(saved_bindings)
            self.recipes.clear()
            self.recipes.update(saved_recipes)
            self._recipe_sources.clear()
            self._recipe_sources.update(saved_sources)
            self._imported.clear()
            self._imported.update(saved_imported)
            raise
        finally:
            self._import_stack.pop()
            self._dir_stack.pop()
            self._source_stack.pop()
        # 📚 成功したときだけ取り込み済みにする。失敗した場合は
        # 直してからもう一度取り込める（対話モードでも同じ）。
        self._imported.add(identity)

    @staticmethod
    def _file_identity(path: Path) -> tuple:
        """📚 ファイルの実体の識別子（無ければ解決済みパス）。"""
        try:
            stat = path.stat()
        except OSError:
            return ("path", str(path))
        return ("inode", stat.st_dev, stat.st_ino)

    @staticmethod
    def _display_path(resolved: Path) -> str:
        # 📚 エラー表示用のパス。作業フォルダの中なら相対パス、
        # 外なら絶対パスで示す（同名ファイルの区別が付く形）。
        try:
            return str(resolved.relative_to(Path.cwd()))
        except ValueError:
            return str(resolved)

    @staticmethod
    def _with_source(message: str, display: str | None) -> str:
        # 📚 「line N: ...」を「ファイル名:N: ...」に直す。すでに
        # ファイル名が付いているメッセージ（入れ子の取り込みや
        # 別ファイルのレシピ内エラー）はそのままにする。
        if display is None:
            return message
        # 📚 置換文字列にパス（Windows の「\\U」など）が入ると
        # 正規表現のエスケープとして誤読されるため関数で返す。
        return re.sub(
            r"^line (\d+):",
            lambda match: f"{display}:{match.group(1)}:",
            message,
            count=1,
        )

    def _define_recipe(self, statement: RecipeDef) -> None:
        if statement.name in self.recipes:
            raise AslRuntimeError(
                f"line {statement.line}: "
                f"レシピ '{statement.name}' はすでに定義されています"
            )
        self.recipes[statement.name] = statement
        self._recipe_sources[statement.name] = self._source_stack[-1]

    def _call(self, call: CallExpr, env: Environment) -> object:
        recipe = self.recipes.get(call.name)
        if recipe is None and call.name in _BUILTIN_ARITY:
            try:
                return self._builtin(call, env)
            except OverflowError:
                # 🔢 巨大な整数を C の long や float へ変換する
                # 組み込み（日付・乱数など）のあふれを、行番号付き
                # 日本語エラーへそろえる（トレースバックにしない）。
                raise AslRuntimeError(
                    f"line {call.line}: 計算結果が大きすぎます"
                ) from None
            except ValueError as error:
                # 🔢 巨大な整数の文字列化の上限超過も同じ扱いにする。
                if "Exceeds the limit" not in str(error):
                    raise
                raise AslRuntimeError(
                    f"line {call.line}: 桁数が大きすぎて表示できません"
                    "（4300 桁を超える整数です）"
                ) from None
        if recipe is None:
            raise AslRuntimeError(
                f"line {call.line}: "
                f"レシピ '{call.name}' は定義されていません"
                f"{_suggestion(call.name, [*self.recipes, *_BUILTIN_ARITY, *KEYWORDS])}"
            )
        if len(call.arguments) != len(recipe.parameters):
            raise AslRuntimeError(
                f"line {call.line}: レシピ '{call.name}' の引数は "
                f"{len(recipe.parameters)} 個ですが、"
                f"{len(call.arguments)} 個渡されています"
            )
        # 🍳 引数は呼び出し側のスコープで評価してから渡す。
        values = [self._value(argument, env) for argument in call.arguments]
        local = Environment(parent=self.env)
        for parameter, value in zip(recipe.parameters, values, strict=True):
            local.bindings[parameter] = value
        try:
            self._execute_all(recipe.body, local)
        except AslRuntimeError as error:
            # 📚 取り込んだファイルのレシピで起きたエラーは、その
            # ファイル名と行番号で示す（呼び出し元の try でも同じ）。
            # 本体定義のレシピは行番号のみが正しく、呼び出し元の
            # import 先ファイル名で上書きされないよう印を付ける。
            wrapped = type(error)(
                self._with_source(
                    str(error), self._recipe_sources.get(call.name)
                )
            )
            wrapped.source_attributed = True
            raise wrapped from None
        except (_BreakSignal, _ContinueSignal) as signal:
            # 🔁 レシピの中の break / continue は、呼び出し元の
            # 繰り返しには効かない（Parser が弾く形の保険）。
            raise AslRuntimeError(
                f"line {signal.line}: break / continue は繰り返し"
                "（repeat / while）の中で使ってください"
            ) from None
        except _ServeSignal as signal:
            return signal.value
        return _NO_VALUE

    # 📌 文字列の整形（Phase 19）
    def _format_builtin(self, values: list[object], line: int) -> object:
        # 🧾 format(書式, 値...) は書式文字列の {} に値を順番に
        # 埋め込む。{0} のように位置を指定すれば、並び替えや
        # 同じ値の繰り返しもできる（{} と {0} の混在は誤り）。
        # {{ と }} は波括弧そのもの。値が足りない・余る、波括弧
        # が閉じていないなどの誤りは行番号付き日本語エラー。
        template = values[0]
        if not isinstance(template, str):
            raise AslRuntimeError(
                f"line {line}: format の書式は文字列で書いてください"
            )
        arguments = values[1:]
        result: list[str] = []
        used: set[int] = set()
        mode: str | None = None
        auto_index = 0
        position = 0
        while position < len(template):
            char = template[position]
            if char == "{":
                if template[position + 1 : position + 2] == "{":
                    result.append("{")
                    position += 2
                    continue
                end = template.find("}", position + 1)
                if end == -1:
                    raise AslRuntimeError(
                        f"line {line}: format の波括弧が"
                        "閉じていません"
                    )
                content = template[position + 1 : end]
                index_text, _, spec = content.partition(":")
                if index_text == "":
                    if mode == "explicit":
                        raise AslRuntimeError(
                            f"line {line}: format では {{}} と"
                            "{{0}} のような位置指定を混ぜられません"
                        )
                    mode = "auto"
                    index = auto_index
                    auto_index += 1
                elif index_text.isascii() and index_text.isdigit():
                    if mode == "auto":
                        raise AslRuntimeError(
                            f"line {line}: format では {{}} と"
                            "{{0}} のような位置指定を混ぜられません"
                        )
                    mode = "explicit"
                    index = (
                        int(index_text) if len(index_text) <= 9 else -1
                    )
                else:
                    raise AslRuntimeError(
                        f"line {line}: format の波括弧の中は"
                        "空か、0 から始まる位置の数で書いてください"
                    )
                if index < 0 or index >= len(arguments):
                    raise AslRuntimeError(
                        f"line {line}: format に渡した値が"
                        "足りません"
                    )
                used.add(index)
                result.append(
                    self._format_value(arguments[index], spec, line)
                )
                position = end + 1
            elif char == "}":
                if template[position + 1 : position + 2] == "}":
                    result.append("}")
                    position += 2
                    continue
                raise AslRuntimeError(
                    f"line {line}: format の波括弧が"
                    "対応していません（}} は }} と書きます）"
                )
            else:
                result.append(char)
                position += 1
        if len(used) != len(arguments):
            raise AslRuntimeError(
                f"line {line}: format に渡した値が "
                f"{len(arguments) - len(used)} 個余っています"
            )
        return "".join(result)

    def _format_value(self, value: object, spec: str, line: int) -> str:
        # 🧾 書式指定 1 つ分を値に適用する。種類は f（小数）・
        # %（百分率）・d（整数）・s（文字列）で、省略した場合は
        # 表示形式そのまま。小数と百分率は小数点以下の桁数を
        # 省略すると 2 桁で、丸めは round と同じ四捨五入
        # （0 から離れる向き）にする。幅は文字数で数える。
        match = _FORMAT_SPEC.fullmatch(spec)
        if match is None or match.group(1) in ("{", "}"):
            raise AslRuntimeError(
                f"line {line}: format の書式指定 ':{spec}' が"
                "正しくありません"
            )
        fill, align, sign, zero, width_text, group, prec_text, kind = (
            match.groups()
        )
        width = (
            int(width_text) if width_text and len(width_text) <= 4 else None
        )
        if width_text and (
            len(width_text) > 4 or width > _FORMAT_WIDTH_LIMIT
        ):
            raise AslRuntimeError(
                f"line {line}: format の幅は "
                f"{_FORMAT_WIDTH_LIMIT} までです"
            )
        precision = (
            int(prec_text)
            if prec_text is not None and len(prec_text) <= 3
            else None
        )
        if prec_text is not None and (
            len(prec_text) > 3 or precision > _FORMAT_PRECISION_LIMIT
        ):
            raise AslRuntimeError(
                f"line {line}: format の小数点以下の桁数は "
                f"{_FORMAT_PRECISION_LIMIT} までです"
            )
        if zero and (fill is not None or align is not None):
            raise AslRuntimeError(
                f"line {line}: format の 0 埋めは寄せ方や"
                "埋める文字と同時には書けません"
            )
        numeric = _is_number(value)
        if kind in ("f", "%", "d") and not numeric:
            raise AslRuntimeError(
                f"line {line}: format の :{kind} は"
                "数値にだけ使えます"
            )
        if kind == "d" and precision is not None:
            raise AslRuntimeError(
                f"line {line}: format の :d に小数点以下の"
                "桁数は書けません"
            )
        if kind == "s" and (sign or zero or group):
            raise AslRuntimeError(
                f"line {line}: format の符号・0 埋め・桁区切りは"
                "数値にだけ使えます"
            )
        if not numeric and (sign or zero or group):
            raise AslRuntimeError(
                f"line {line}: format の符号・0 埋め・桁区切りは"
                "数値にだけ使えます"
            )
        if numeric and kind in (None, "s") and precision is not None:
            raise AslRuntimeError(
                f"line {line}: format で数値の小数点以下の"
                "桁数を決めるときは :.2f のように f か % を"
                "付けてください"
            )
        if (
            numeric
            and (sign or zero or group or kind in ("f", "%", "d"))
            and not math.isfinite(value)
        ):
            raise AslRuntimeError(
                f"line {line}: format で整形できるのは"
                "有限の数値だけです"
            )

        sign_text = ""
        if numeric and kind != "s":
            negative = value < 0 or math.copysign(1.0, value) < 0
            if negative:
                sign_text = "-"
            elif sign == "+":
                sign_text = "+"
            elif sign == " ":
                sign_text = " "
            magnitude = abs(value)
            if kind in ("f", "%"):
                digits = 2 if precision is None else precision
                decimal = (
                    Decimal(str(magnitude))
                    if isinstance(magnitude, float)
                    else Decimal(magnitude)
                )
                with localcontext() as context:
                    context.prec = max(
                        50,
                        len(decimal.as_tuple().digits) + digits + 10,
                        decimal.adjusted() + digits + 10,
                    )
                    if kind == "%":
                        decimal *= 100
                    quantized = decimal.quantize(
                        Decimal(1).scaleb(-digits),
                        rounding=ROUND_HALF_UP,
                    )
                core = format(quantized, "f")
            elif kind == "d":
                if isinstance(magnitude, float) and not (
                    magnitude.is_integer()
                ):
                    raise AslRuntimeError(
                        f"line {line}: format の :d は整数の"
                        "値にだけ使えます"
                    )
                core = str(int(magnitude))
            elif group and isinstance(magnitude, float):
                # 🧾 大きな小数は 1e+20 のような表示になるため、
                # 桁区切りを付けるときは通常の数字の並びにする。
                core = format(Decimal(str(magnitude)), "f")
            else:
                core = self._display(magnitude)
            if group:
                integer_part, dot, fraction_part = core.partition(".")
                grouped = f"{int(integer_part):,}"
                core = grouped + dot + fraction_part
            if kind == "%":
                core += "%"
        else:
            core = self._display(value)
            if precision is not None:
                # 🧾 文字列（と表示形式）は桁数で切り詰める。
                core = core[:precision]

        if width is None or width <= len(sign_text) + len(core):
            return sign_text + core
        padding = width - len(sign_text) - len(core)
        if zero:
            # 🧾 0 埋めは符号の後ろ、数字の前に 0 を並べる。
            return sign_text + "0" * padding + core
        fill_char = fill if fill is not None else " "
        effective_align = align
        if effective_align is None:
            effective_align = ">" if numeric and kind != "s" else "<"
        if effective_align == "<":
            return sign_text + core + fill_char * padding
        if effective_align == ">":
            return fill_char * padding + sign_text + core
        left = padding // 2
        return (
            fill_char * left
            + sign_text
            + core
            + fill_char * (padding - left)
        )

    # 📌 型の確認（Phase 18）
    def _type_builtin(self, name: str, value: object) -> object:
        # 🔍 type_of は型名を日本語の文字列で返す（数値・文字列・
        # 真偽値・リスト・辞書の 5 種）。判定は真偽値で返す。
        # 数値は整数と小数を区別しない型のままなので、type_of は
        # どちらも「数値」。is_integer / is_decimal は値の形だけを
        # 見て、2.0 は整数、2.5 は小数として扱う。真偽値は数値
        # ではないので、is_number / is_integer / is_decimal は
        # すべて false になる。
        if name == "type_of":
            if isinstance(value, bool):
                return "真偽値"
            if _is_number(value):
                return "数値"
            if isinstance(value, str):
                return "文字列"
            if isinstance(value, list):
                return "リスト"
            if isinstance(value, dict):
                return "辞書"
            return "なし"
        if name == "is_number":
            return _is_number(value)
        if name == "is_text":
            return isinstance(value, str)
        if name == "is_boolean":
            return isinstance(value, bool)
        if name == "is_list":
            return isinstance(value, list)
        if name == "is_dict":
            return isinstance(value, dict)
        if not _is_number(value) or (
            isinstance(value, float) and not math.isfinite(value)
        ):
            return False
        integral = isinstance(value, int) or value.is_integer()
        return integral if name == "is_integer" else not integral

    # 📌 時間待ち（Phase 17）
    def _wait_builtin(self, value: object, line: int) -> object:
        # ⏳ 指定した秒数だけ待って、待った秒数をそのまま返す
        # （文としても式としても使える）。0 秒は待たずに進む。
        # 負の数・上限（3600 秒）超え・数値でない値は行番号付き
        # 日本語エラーで、try / rescue で受け止められる。
        # 待っている間の Ctrl-C は中断としてそのまま外へ出す。
        if not _is_number(value) or (
            isinstance(value, float) and not math.isfinite(value)
        ):
            raise AslRuntimeError(
                f"line {line}: wait の秒数は数値で書いてください"
            )
        if value < 0:
            raise AslRuntimeError(
                f"line {line}: wait の秒数は 0 以上で書いてください"
            )
        if value > _WAIT_LIMIT:
            raise AslRuntimeError(
                f"line {line}: wait で待てるのは {_WAIT_LIMIT} 秒"
                "（1 時間）までです"
            )
        self._sleeper(float(value))
        return value

    # 📌 環境変数の読み取り（Phase 16）
    def _env_builtin(
        self, name: str, values: list[object], line: int
    ) -> object:
        # 🌡️ 名前を指定して値を文字列で受け取る。書き換えは
        # しない（読み取り専用）。無いときは、env は空の文字列
        # （2 つ目の引数があればその既定値）を返し、has_env は
        # false を返す。空の文字列が設定されている場合は「ある」
        # として扱い、既定値は使わない。
        var_name = self._require_string(values[0], line, name)
        if not var_name or "=" in var_name or "\x00" in var_name:
            raise AslRuntimeError(
                f"line {line}: {name} の名前は空でない文字列で"
                "書いてください（= は含められません）"
            )
        source = os.environ if self._environ is None else self._environ
        if name == "has_env":
            return var_name in source
        default = ""
        if len(values) == 2:
            default = self._require_string(values[1], line, name)
        return source.get(var_name, default)

    # 📅 Evaluator 名で相互参照する日付の静的メソッドは、
    # 参照先を変えずに済むよう本体側に残す。

    @staticmethod
    def _parse_moment(
        value: object, line: int, name: str
    ) -> tuple[datetime.datetime, bool]:
        if not isinstance(value, str):
            raise AslRuntimeError(
                f"line {line}: {name} に渡せるのは日付・日時の"
                "文字列だけです"
            )
        matched = _DATE_TEXT.fullmatch(value.strip())
        if matched is None:
            raise AslRuntimeError(
                f"line {line}: '{value}' は日付・日時の形では"
                "ありません（例: \"2026-12-23\"、"
                "\"2026-12-23 13:05:09\"）"
            )
        groups = matched.groups()
        has_time = groups[3] is not None
        parts = [int(group) for group in groups if group is not None]
        moment = Evaluator._make_moment(parts, line, name)
        return moment, has_time

    @staticmethod
    def _days_in_month(year: int, month: int) -> int:
        # 📅 月の日数。2 月はうるう年かどうかで変わる。
        if month == 2:
            return 29 if Evaluator._is_leap_year(year) else 28
        return 30 if month in (4, 6, 9, 11) else 31

    @staticmethod
    def _shift_months(
        moment: datetime.datetime, months: int
    ) -> datetime.datetime | None:
        # 📅 月を足す。足した先にその日が無ければ、その月の
        # 最後の日に寄せる（1 月 31 日の 1 か月後は 2 月末日）。
        # 日付の範囲（1 年から 9999 年）を超えたら None。
        index = moment.year * 12 + (moment.month - 1) + months
        year, month_zero = divmod(index, 12)
        if not 1 <= year <= 9999:
            return None
        month = month_zero + 1
        day = min(
            moment.day, Evaluator._days_in_month(year, month)
        )
        return moment.replace(year=year, month=month, day=day)

    @staticmethod
    def _complete_months(
        start: datetime.date, end: datetime.date
    ) -> int:
        # 📅 開始から終了までにまるごと過ぎた月数（符号付き）。
        # 月末への寄せは add_months とそろえるので、1 月 31 日
        # から 2 月 28 日までは 1 か月と数える。逆向きは符号を
        # 変えた同じ数にする。
        if end < start:
            return -Evaluator._complete_months(end, start)
        months = (end.year - start.year) * 12 + (
            end.month - start.month
        )
        anchor = Evaluator._shift_months(
            datetime.datetime(start.year, start.month, start.day),
            months,
        )
        if anchor is None or anchor.date() > end:
            months -= 1
        return months

    @staticmethod
    def _business_days_between(
        start: datetime.date, end: datetime.date
    ) -> int:
        # 📅 開始の日を含まず、終了の日を含む営業日（平日）の
        # 数。逆向きは符号を変えた同じ数にするので、
        # add_business_days と往復できる。
        if end < start:
            return -Evaluator._business_days_between(end, start)
        days = (end - start).days
        weeks, rest = divmod(days, 7)
        # 📅 まるごとの週は 1 週に平日が 5 日。残りは終了の
        # 日から遡って平日を数える。
        count = weeks * 5
        for offset in range(rest):
            if (end - datetime.timedelta(days=offset)).weekday() < 5:
                count += 1
        return count

    @staticmethod
    def _require_candidates(
        value: object, line: int, name: str
    ) -> list[str]:
        # 🔤 候補は空でない文字列のリスト。重複は最初に
        # 現れたものだけを残す。
        parts = Evaluator._require_list(value, line, name)
        candidates: list[str] = []
        for part in parts:
            if not isinstance(part, str) or not part:
                raise AslRuntimeError(
                    f"line {line}: {name} の候補は空でない"
                    "文字列のリストで書いてください"
                )
            if part not in candidates:
                candidates.append(part)
        return candidates

    @staticmethod
    def _require_number(
        value: object, line: int, name: str
    ) -> int | float:
        if not _is_number(value):
            raise AslRuntimeError(
                f"line {line}: {name} に渡せるのは数値だけです"
            )
        return value

    @staticmethod
    def _require_integer(
        value: object, line: int, name: str, label: str
    ) -> int:
        if not _is_number(value):
            raise AslRuntimeError(
                f"line {line}: {name} の{label}は数値で書いてください"
            )
        if isinstance(value, float) and not value.is_integer():
            raise AslRuntimeError(
                f"line {line}: {name} の{label}は整数で書いてください"
            )
        return int(value)

    @staticmethod
    def _slice_position(value: object, line: int, label: str) -> int:
        if not _is_number(value):
            raise AslRuntimeError(
                f"line {line}: slice の{label}は数値で書いてください"
            )
        if isinstance(value, float) and not value.is_integer():
            raise AslRuntimeError(
                f"line {line}: slice の{label}は整数で書いてください"
            )
        position = int(value)
        if position < 0:
            raise AslRuntimeError(
                f"line {line}: slice の{label}は 0 以上で書いてください"
            )
        return position

    @staticmethod
    def _require_list(value: object, line: int, name: str) -> list:
        if not isinstance(value, list):
            raise AslRuntimeError(
                f"line {line}: {name} に渡せるのはリストだけです"
            )
        return value

    @staticmethod
    def _require_dict(value: object, line: int, name: str) -> dict:
        if not isinstance(value, dict):
            raise AslRuntimeError(
                f"line {line}: {name} に渡せるのは辞書だけです"
            )
        return value

    @staticmethod
    def _require_key(value: object, line: int, name: str) -> str:
        if not isinstance(value, str):
            raise AslRuntimeError(
                f"line {line}: {name} のキーは文字列で書いてください"
            )
        return value

    @staticmethod
    def _require_string(value: object, line: int, name: str) -> str:
        if not isinstance(value, str):
            raise AslRuntimeError(
                f"line {line}: {name} に渡せるのは文字列だけです"
            )
        return value

    def _checked_index(
        self,
        target: object,
        index_expr: object,
        env: Environment,
        line: int,
        *,
        for_assign: bool = False,
    ) -> int | str:
        # 🧺 リストと文字列の添字は 0 始まりの整数、辞書の添字は
        # 文字列のキー。対象や添字の型が合わない・範囲外・無いキーは、
        # すべて日本語エラーにする。辞書への代入だけは、無いキーでも
        # 新しい組を作れるのでエラーにしない。
        if not isinstance(target, (list, str, dict)):
            raise AslRuntimeError(
                f"line {line}: 添字で取り出せるのは"
                "リストか文字列か辞書だけです"
            )
        index = self._value(index_expr, env)
        if isinstance(target, dict):
            if not isinstance(index, str):
                raise AslRuntimeError(
                    f"line {line}: 辞書のキーは文字列で書いてください"
                )
            if not for_assign and index not in target:
                raise AslRuntimeError(
                    f"line {line}: キー '{index}' は辞書にありません"
                    f"{_suggestion(index, target)}"
                )
            return index
        if not _is_number(index):
            raise AslRuntimeError(
                f"line {line}: 添字は数値で書いてください"
            )
        if isinstance(index, float) and not index.is_integer():
            raise AslRuntimeError(
                f"line {line}: 添字は整数で書いてください"
            )
        position = int(index)
        if position < 0 or position >= len(target):
            unit = "文字" if isinstance(target, str) else "個"
            noun = "文字" if isinstance(target, str) else "要素"
            # 🔢 巨大な整数は文字列化自体が失敗するため伏せる。
            shown = (
                position if position.bit_length() <= 200 else "大きすぎる数"
            )
            raise AslRuntimeError(
                f"line {line}: 添字 {shown} は範囲外です"
                f"（{noun}は {len(target)} {unit}です）"
            )
        return position

    def _execute_if(self, statement: IfStatement, env: Environment) -> None:
        condition = self._value(statement.condition, env)
        if not isinstance(condition, bool):
            raise AslRuntimeError(
                f"line {statement.line}: "
                "if の条件は true か false で書いてください"
            )
        if condition:
            self._execute_all(statement.then_branch, env)
        elif statement.else_branch is not None:
            self._execute_all(statement.else_branch, env)

    def _execute_repeat(
        self, statement: RepeatStatement, env: Environment
    ) -> None:
        line = statement.line
        count = self._value(statement.count, env)
        if not _is_number(count):
            raise AslRuntimeError(
                f"line {line}: repeat の回数は数値で書いてください"
            )
        # ⚠️ 小数の整数チェックは float.is_integer() で行う。
        # inf / nan は False を返すので「整数で書いてください」に倒れ、
        # int() 変換時の OverflowError / ValueError を避けられる。
        if isinstance(count, float) and not count.is_integer():
            raise AslRuntimeError(
                f"line {line}: repeat の回数は整数で書いてください"
            )
        if count < 0:
            raise AslRuntimeError(
                f"line {line}: repeat の回数は 0 以上で書いてください"
            )
        for _ in range(int(count)):
            try:
                self._execute_all(statement.body, env)
            except _ContinueSignal:
                continue
            except _BreakSignal:
                break

    def _execute_while(
        self, statement: WhileStatement, env: Environment
    ) -> None:
        line = statement.line
        iterations = 0
        while True:
            condition = self._value(statement.condition, env)
            if not isinstance(condition, bool):
                raise AslRuntimeError(
                    f"line {line}: "
                    "while の条件は true か false で書いてください"
                )
            if not condition:
                return
            iterations += 1
            if iterations > _WHILE_LIMIT:
                raise AslRuntimeError(
                    f"line {line}: while の繰り返しが "
                    f"{_WHILE_LIMIT} 回を超えました"
                    "（条件が変わらず、終わらなくなっていないか"
                    "確かめてください）"
                )
            try:
                self._execute_all(statement.body, env)
            except _ContinueSignal:
                continue
            except _BreakSignal:
                return

    def _value(self, expression: object, env: Environment) -> object:
        if isinstance(expression, StringLiteral):
            return expression.value
        if isinstance(expression, NumberLiteral):
            return expression.value
        if isinstance(expression, BoolLiteral):
            return expression.value
        if isinstance(expression, Identifier):
            return env.lookup(expression.name, expression.line)
        if isinstance(expression, ListLiteral):
            # 🧺 リテラルは評価のたびに新しいリストを作る
            # （repeat やレシピの繰り返しで使い回されない）。
            return [
                self._value(element, env) for element in expression.elements
            ]
        if isinstance(expression, DictLiteral):
            # 📖 リテラルは評価のたびに新しい辞書を作る。キーは
            # 文字列だけを受け付け、同じキーが重なったら後の値で
            # 上書きする（代入と同じ流儀。並び順は最初の位置のまま）。
            result: dict[str, object] = {}
            for key_expr, value_expr in expression.entries:
                key = self._value(key_expr, env)
                if not isinstance(key, str):
                    raise AslRuntimeError(
                        f"line {expression.line}: "
                        "辞書のキーは文字列で書いてください"
                    )
                result[key] = self._value(value_expr, env)
            return result
        if isinstance(expression, IndexExpr):
            target = self._value(expression.target, env)
            index = self._checked_index(
                target, expression.index, env, expression.line
            )
            assert isinstance(target, (list, str, dict))
            return target[index]
        if isinstance(expression, AskExpr):
            return self._ask(expression, env)
        if isinstance(expression, CallExpr):
            value = self._call(expression, env)
            if value is _NO_VALUE:
                raise AslRuntimeError(
                    f"line {expression.line}: "
                    f"レシピ '{expression.name}' は値を返しません"
                    "（serve がありません）"
                )
            return value
        if isinstance(expression, BinaryExpr):
            # 🧮 左結合の平坦な式（1 + 1 + 1 + ...）は項数分の
            # 再帰にならないよう、左の背骨を反復でたどる。
            # 評価順序は再帰版と同じ（左から順に右辺を評価する）。
            spine: list[BinaryExpr] = []
            node: object = expression
            while isinstance(node, BinaryExpr):
                spine.append(node)
                node = node.left
            result = self._value(node, env)
            for binary in reversed(spine):
                right = self._value(binary.right, env)
                result = self._binary_values(
                    result, right, binary.operator, binary.line
                )
            return result

        raise RuntimeError("unknown AST node")

    def _ask(self, expression: AskExpr, env: Environment) -> str:
        prompt = self._display(self._value(expression.prompt, env))
        try:
            answer = self._input(prompt)
        except EOFError:
            raise InputEndedError(
                f"line {expression.line}: 入力が終わりました"
                "（ask に答える入力がありません）"
            ) from None
        # 💬 入力は文字列のまま返す。数値として使いたい場合は
        # number(ask "個数は？") のように明示して変換する。
        return answer if isinstance(answer, str) else str(answer)

    def _binary_values(
        self, left: object, right: object, operator: str, line: int
    ) -> object:

        if operator == "+":
            # 🧵 どちらかが文字列なら、もう一方を表示形式に直して結合する。
            if isinstance(left, str) or isinstance(right, str):
                return self._display(left) + self._display(right)
            if isinstance(left, list) and isinstance(right, list):
                # 🧺 リスト同士の + は新しいリストを作る（元の 2 つは
                # 変わらない。中の要素は参照のまま共有する）。
                return [*left, *right]
            if isinstance(left, dict) and isinstance(right, dict):
                # 📖 辞書同士の + は新しい辞書を作る。同じキーは
                # 右側の値で上書きし、元の 2 つは変わらない。
                return {**left, **right}
            if isinstance(left, dict):
                raise AslRuntimeError(
                    f"line {line}: 辞書に足せるのは辞書か文字列だけです"
                )
            if isinstance(left, list) or isinstance(right, list):
                raise AslRuntimeError(
                    f"line {line}: リストに足せるのはリストか文字列だけです"
                )
            if isinstance(right, dict):
                raise AslRuntimeError(
                    f"line {line}: 辞書に足せるのは辞書か文字列だけです"
                )
            return self._arithmetic(left, right, operator, line)

        if operator in ("==", "!="):
            equal = self._equal(left, right, set())
            return equal if operator == "==" else not equal

        if operator in ("<", "<=", ">", ">="):
            if not _is_number(left) or not _is_number(right):
                raise AslRuntimeError(f"line {line}: 比べられるのは数値だけです")
            if operator == "<":
                return left < right
            if operator == "<=":
                return left <= right
            if operator == ">":
                return left > right
            return left >= right

        return self._arithmetic(left, right, operator, line)

    def _arithmetic(
        self, left: object, right: object, operator: str, line: int
    ) -> int | float:
        if not _is_number(left) or not _is_number(right):
            raise AslRuntimeError(f"line {line}: 計算できるのは数値だけです")
        try:
            if operator == "+":
                return left + right
            if operator == "-":
                return left - right
            if operator == "*":
                return left * right
            if operator == "/":
                if right == 0:
                    raise AslRuntimeError(
                        f"line {line}: 0 で割ることはできません"
                    )
                return left / right
            if operator == "%":
                # 🔢 余りの符号は割る数の符号に合わせる
                # （-10 % 3 は 2、10 % -3 は -2）。
                if right == 0:
                    raise AslRuntimeError(
                        f"line {line}: 0 で割った余りは求められません"
                    )
                return left % right
        except OverflowError:
            # 🔢 巨大な整数と小数の混合演算など、float 化できない計算。
            raise AslRuntimeError(
                f"line {line}: 計算結果が大きすぎます"
            ) from None

        raise AslRuntimeError(f"line {line}: 知らない演算子 '{operator}' です")

    @classmethod
    def _equal(
        cls, left: object, right: object, seen: set[tuple[int, int]]
    ) -> bool:
        # 🔀 真偽値とそれ以外の型は「別の型」として扱う。
        # Python の素の == では 1 == true が真になってしまうため。
        if isinstance(left, bool) != isinstance(right, bool):
            return False
        if isinstance(left, dict) or isinstance(right, dict):
            # 📖 辞書はキーと値を比べる（並び順は関係ない。入れ子も
            # たどり、自分自身を含む辞書でも止まるよう組を覚える）。
            if not isinstance(left, dict) or not isinstance(right, dict):
                return False
            pair = (id(left), id(right))
            if pair in seen:
                return True
            seen.add(pair)
            return left.keys() == right.keys() and all(
                cls._equal(left[key], right[key], seen) for key in left
            )
        if isinstance(left, list) or isinstance(right, list):
            # 🧺 リストは中身を要素ごとに比べる（入れ子もたどる）。
            # 自分自身を含むリストでも止まるよう、比べた組を覚える。
            if not isinstance(left, list) or not isinstance(right, list):
                return False
            pair = (id(left), id(right))
            if pair in seen:
                return True
            seen.add(pair)
            return len(left) == len(right) and all(
                cls._equal(item_left, item_right, seen)
                for item_left, item_right in zip(left, right, strict=True)
            )
        return left == right

    @classmethod
    def _display(cls, value: object) -> str:
        return cls._display_inner(value, set())

    @classmethod
    def _display_inner(cls, value: object, seen: set[int]) -> str:
        # 💡 真偽値は Python の True / False ではなく言語の綴りで出す。
        if isinstance(value, bool):
            return "true" if value else "false"
        if isinstance(value, dict):
            # 📖 {"卵": 2, "牛乳": 1} の形。キーは引用符付きで出し、
            # 自分自身を含む辞書は {...} と省略して止める。
            if id(value) in seen:
                return "{...}"
            seen.add(id(value))
            try:
                items = ", ".join(
                    f'"{key}": {cls._display_element(item, seen)}'
                    for key, item in value.items()
                )
            finally:
                seen.discard(id(value))
            return f"{{{items}}}"
        if isinstance(value, list):
            # 🧺 [1, "卵", true] の形。文字列要素は引用符付きで出し、
            # 自分自身を含むリストは [...] と省略して止める。
            if id(value) in seen:
                return "[...]"
            seen.add(id(value))
            try:
                items = ", ".join(
                    cls._display_element(item, seen) for item in value
                )
            finally:
                seen.discard(id(value))
            return f"[{items}]"
        if isinstance(value, int) and value.bit_length() > 14000:
            # 🔢 4300 桁を超える整数は文字列化自体が失敗するため、
            # トレースバックではなく日本語エラーにする。
            raise AslRuntimeError(
                "桁数が大きすぎて表示できません"
                "（4300 桁を超える整数です）"
            )
        return str(value)

    @classmethod
    def _display_element(cls, value: object, seen: set[int]) -> str:
        if isinstance(value, str):
            return f'"{value}"'
        return cls._display_inner(value, seen)
