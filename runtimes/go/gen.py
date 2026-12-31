#!/usr/bin/env python3
"""📌 Python版（src/asl）をGoへ機械変換する生成器

手作業で1,979種の組み込みを移植する代わりに、挙動の正である
Python版ソースそのものを、標準ライブラリのみのGoランタイム
（py*.go）の上で動くGoコード（gen_*.go）へ変換する。
Python版を直したら、このスクリプトで再生成する。

使い方: python3 runtimes/go/gen.py
"""

import ast
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
SRC = ROOT / "src" / "asl"
OUT = pathlib.Path(__file__).resolve().parent

# 💡 依存順（先に初期化する）
MODULES = [
    "__init__",
    "tokens",
    "ast",
    "suggestions",
    "lexer",
    "parser",
    "formatter",
    "_evaluator_common",
    "_evaluator_arity",
    "_evaluator_builtin_groups",
    "_evaluator_builtin",
    "_evaluator_collection",
    "_evaluator_data_format",
    "_evaluator_date",
    "_evaluator_dict",
    "_evaluator_dict_expansion",
    "_evaluator_encoding",
    "_evaluator_file",
    "_evaluator_file_expansion",
    "_evaluator_json_csv",
    "_evaluator_list",
    "_evaluator_list_expansion",
    "_evaluator_numeric",
    "_evaluator_numeric_expansion",
    "_evaluator_pattern",
    "_evaluator_random",
    "_evaluator_random_distribution",
    "_evaluator_statistics",
    "_evaluator_statistics_calc",
    "_evaluator_string",
    "evaluator",
    "lsp",
    "cli",
]

BINOPS = {
    ast.Add: "+", ast.Sub: "-", ast.Mult: "*", ast.Div: "/",
    ast.FloorDiv: "//", ast.Mod: "%", ast.Pow: "**",
    ast.BitAnd: "&", ast.BitOr: "|", ast.BitXor: "^",
    ast.LShift: "<<", ast.RShift: ">>", ast.MatMult: "@",
}
CMPOPS = {
    ast.Eq: "==", ast.NotEq: "!=", ast.Lt: "<", ast.LtE: "<=",
    ast.Gt: ">", ast.GtE: ">=", ast.In: "in", ast.NotIn: "not in",
    ast.Is: "is", ast.IsNot: "is not",
}


def go_str(s):
    """💡 Goの文字列リテラルにする"""
    out = []
    for ch in s:
        o = ord(ch)
        if ch == '"':
            out.append('\\"')
        elif ch == "\\":
            out.append("\\\\")
        elif ch == "\n":
            out.append("\\n")
        elif ch == "\r":
            out.append("\\r")
        elif ch == "\t":
            out.append("\\t")
        elif o < 0x20 or o == 0x7F:
            out.append(f"\\x{o:02x}")
        elif o in (0xFEFF, 0x200B, 0x200C, 0x200D, 0x2060) or \
                0x202A <= o <= 0x202E:
            out.append(f"\\u{o:04x}")
        else:
            out.append(ch)
    return '"' + "".join(out) + '"'


class Scope:
    """💡 名前解決のスコープ（module / class / function / comprehension）"""

    def __init__(self, kind, parent=None):
        self.kind = kind
        self.parent = parent
        self.locals = set()  # 💡 ローカル変数名
        self.params = set()
        self.class_name = None  # 💡 メソッド内のsuper()用
        self.self_name = None
        self.class_vars_name = "classVars"

    def lookup(self, name):
        """💡 (種別, スコープ) を返す。種別: local/global/builtin/class"""
        scope = self
        while scope is not None:
            if scope.kind in ("function", "comprehension"):
                if name in scope.locals:
                    return ("local", scope)
            elif scope.kind == "class":
                # 💡 メソッドからはクラススコープが見えないため、
                # クラス直下でのみ参照する
                if scope is self and name in scope.locals:
                    return ("class", scope)
            elif scope.kind == "module":
                if name in scope.locals:
                    return ("global", scope)
                return ("builtin", scope)
            scope = scope.parent
        return ("builtin", None)


def collect_locals(body, params=()):
    """💡 関数本体で束縛される名前を集める（入れ子関数は除く）"""
    names = set(params)

    def visit(node):
        if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef,
                             ast.ClassDef)):
            names.add(node.name)
            # 💡 既定値・デコレータ内のwalrusは外側に属する
            for dec in node.decorator_list:
                visit(dec)
            if isinstance(node, ast.FunctionDef):
                for d in node.args.defaults + node.args.kw_defaults:
                    if d is not None:
                        visit(d)
            return
        if isinstance(node, ast.Lambda):
            for d in node.args.defaults + node.args.kw_defaults:
                if d is not None:
                    visit(d)
            return
        if isinstance(node, (ast.ListComp, ast.SetComp, ast.DictComp,
                             ast.GeneratorExp)):
            # 💡 最外の反復対象だけ外側で評価される
            visit(node.generators[0].iter)
            return
        if isinstance(node, ast.Name) and isinstance(node.ctx, ast.Store):
            names.add(node.id)
        if isinstance(node, ast.ExceptHandler) and node.name:
            names.add(node.name)
        if isinstance(node, (ast.Import, ast.ImportFrom)):
            for alias in node.names:
                names.add(alias.asname or alias.name.split(".")[0])
        for child in ast.iter_child_nodes(node):
            visit(child)

    for stmt in body:
        visit(stmt)
    return names


class Generator:
    def __init__(self, module_name, tree):
        self.module = module_name
        self.tree = tree
        self.lines = []
        self.indent = 0
        self.temp = 0
        self.module_scope = Scope("module")
        self.module_scope.locals = collect_locals(tree.body)
        # 💡 モジュール名の接頭辞（__init__はinit）
        self.prefix = "asl_" + ("init" if module_name == "__init__"
                                else module_name) + "_"

    def emit(self, line=""):
        self.lines.append("\t" * self.indent + line if line else "")

    def new_temp(self, hint="tmp"):
        self.temp += 1
        return f"t{self.temp}_{hint}"

    def global_name(self, name):
        return self.prefix + name

    # 📌 モジュール全体
    def generate(self):
        self.emit("// 📌 生成コード: src/asl/" + self.module +
                  ".py から gen.py で変換（手編集しない）")
        self.emit("package main")
        self.emit()
        # 💡 グローバル変数
        for name in sorted(self.module_scope.locals):
            self.emit(f"var {self.global_name(name)} any = pyUnbound")
        self.emit()
        init_name = "aslInit_" + ("init" if self.module == "__init__"
                                  else self.module)
        self.emit(f"func {init_name}() {{")
        self.indent += 1
        self.emit("__name__ := " + go_str(
            "asl" if self.module == "__init__"
            else "asl." + self.module))
        self.emit("_ = __name__")
        for stmt in self.tree.body:
            self.stmt(stmt, self.module_scope)
        self.indent -= 1
        self.emit("}")
        return "\n".join(self.lines) + "\n"

    # 📌 文
    def stmt(self, node, scope):
        method = getattr(self, "stmt_" + type(node).__name__, None)
        if method is None:
            raise NotImplementedError(
                f"{self.module}:{node.lineno} {type(node).__name__}")
        method(node, scope)

    def stmts(self, body, scope):
        if not body:
            self.emit("_ = 0")
        for stmt in body:
            self.stmt(stmt, scope)
            if isinstance(stmt, (ast.Return, ast.Break, ast.Continue)):
                break

    def stmt_Expr(self, node, scope):
        # 💡 docstringは読み飛ばす
        if isinstance(node.value, ast.Constant) and \
                isinstance(node.value.value, str):
            return
        self.emit("_ = " + self.expr(node.value, scope))

    def stmt_Pass(self, node, scope):
        self.emit("_ = 0")

    def stmt_Return(self, node, scope):
        value = self.expr(node.value, scope) if node.value else "nil"
        self.emit(f"panic(pyReturnSignal{{value: {value}}})")

    def stmt_Break(self, node, scope):
        self.emit("panic(pyBreakSignal{})")

    def stmt_Continue(self, node, scope):
        self.emit("panic(pyContinueSignal{})")

    def stmt_Assign(self, node, scope):
        value = self.expr(node.value, scope)
        if len(node.targets) > 1:
            tmp = self.new_temp("assign")
            self.emit(f"{tmp} := {value}")
            for target in node.targets:
                self.assign(target, tmp, scope)
        else:
            self.assign(node.targets[0], value, scope)

    def stmt_AnnAssign(self, node, scope):
        if node.value is not None:
            self.assign(node.target, self.expr(node.value, scope), scope)

    def stmt_AugAssign(self, node, scope):
        op = BINOPS[type(node.op)]
        target = node.target
        if isinstance(target, ast.Name):
            current = self.load_name(target.id, scope)
            value = self.expr(node.value, scope)
            self.store_name(target.id,
                            f"pyAugAssign({go_str(op)}, {current}, {value})",
                            scope)
        elif isinstance(target, ast.Attribute):
            obj = self.new_temp("obj")
            self.emit(f"{obj} := {self.expr(target.value, scope)}")
            value = self.expr(node.value, scope)
            self.emit(f"pySetAttr({obj}, {go_str(target.attr)}, "
                      f"pyAugAssign({go_str(op)}, "
                      f"pyAttr({obj}, {go_str(target.attr)}), {value}))")
        elif isinstance(target, ast.Subscript):
            obj = self.new_temp("obj")
            idx = self.new_temp("idx")
            self.emit(f"{obj} := {self.expr(target.value, scope)}")
            self.emit(f"{idx} := {self.subscript_index(target.slice, scope)}")
            value = self.expr(node.value, scope)
            self.emit(f"pySetItem({obj}, {idx}, "
                      f"pyAugAssign({go_str(op)}, "
                      f"pySubscript({obj}, {idx}), {value}))")
        else:
            raise NotImplementedError("AugAssign target")

    def stmt_If(self, node, scope):
        self.emit(f"if pyTruthy({self.expr(node.test, scope)}) {{")
        self.indent += 1
        self.stmts(node.body, scope)
        self.indent -= 1
        if node.orelse:
            self.emit("} else {")
            self.indent += 1
            self.stmts(node.orelse, scope)
            self.indent -= 1
        self.emit("}")

    def stmt_While(self, node, scope):
        broke = self.new_temp("broke")
        if node.orelse:
            self.emit(f"{broke} := false")
        self.emit(f"for pyTruthy({self.expr(node.test, scope)}) {{")
        self.indent += 1
        code = self.new_temp("code")
        self.emit(f"{code} := pyRunLoopBody(func() {{")
        self.indent += 1
        self.stmts(node.body, scope)
        self.indent -= 1
        self.emit("})")
        if node.orelse:
            self.emit(f"if {code} == 1 {{ {broke} = true; break }}")
        else:
            self.emit(f"if {code} == 1 {{ break }}")
        self.indent -= 1
        self.emit("}")
        if node.orelse:
            self.emit(f"if !{broke} {{")
            self.indent += 1
            self.stmts(node.orelse, scope)
            self.indent -= 1
            self.emit("}")

    def stmt_For(self, node, scope):
        it = self.new_temp("iter")
        broke = self.new_temp("broke")
        self.emit(f"{it} := pyIterate({self.expr(node.iter, scope)})")
        if node.orelse:
            self.emit(f"{broke} := false")
        self.emit("for {")
        self.indent += 1
        item = self.new_temp("item")
        ok = self.new_temp("ok")
        self.emit(f"{item}, {ok} := {it}.next()")
        self.emit(f"if !{ok} {{ break }}")
        self.assign(node.target, item, scope)
        code = self.new_temp("code")
        self.emit(f"{code} := pyRunLoopBody(func() {{")
        self.indent += 1
        self.stmts(node.body, scope)
        self.indent -= 1
        self.emit("})")
        if node.orelse:
            self.emit(f"if {code} == 1 {{ {broke} = true; break }}")
        else:
            self.emit(f"if {code} == 1 {{ break }}")
        self.indent -= 1
        self.emit("}")
        if node.orelse:
            self.emit(f"if !{broke} {{")
            self.indent += 1
            self.stmts(node.orelse, scope)
            self.indent -= 1
            self.emit("}")

    def stmt_Try(self, node, scope):
        # 💡 try/except/finallyはクロージャ＋deferで再現する
        handled = self.new_temp("handled")
        if node.orelse:
            self.emit(f"{handled} := false")
        self.emit("func() {")
        self.indent += 1
        if node.finalbody:
            self.emit("defer func() {")
            self.indent += 1
            self.stmts(node.finalbody, scope)
            self.indent -= 1
            self.emit("}()")
        if node.handlers:
            exc = self.new_temp("exc")
            self.emit("defer func() {")
            self.indent += 1
            self.emit(f"{exc} := recover()")
            self.emit(f"if {exc} == nil {{ return }}")
            for handler in node.handlers:
                if handler.type is None:
                    cond = f"pyIsExc({exc})"
                else:
                    cond = (f"pyExcMatches({exc}, "
                            f"{self.expr(handler.type, scope)})")
                self.emit(f"if {cond} {{")
                self.indent += 1
                if node.orelse:
                    self.emit(f"{handled} = true")
                self.emit(f"pyCurrentExc = append(pyCurrentExc, {exc})")
                self.emit("defer func() { pyCurrentExc = "
                          "pyCurrentExc[:len(pyCurrentExc)-1] }()")
                if handler.name:
                    self.store_name(handler.name, exc, scope)
                    # 💡 except節を抜けると名前は消える（panic離脱時も実行）
                    self.emit("defer func() {")
                    self.indent += 1
                    self.store_name(handler.name, "pyUnbound", scope)
                    self.indent -= 1
                    self.emit("}()")
                self.stmts(handler.body, scope)
                if not (
                    handler.body
                    and isinstance(
                        handler.body[-1],
                        (ast.Return, ast.Break, ast.Continue),
                    )
                ):
                    self.emit("return")
                self.indent -= 1
                self.emit("}")
            self.emit(f"panic({exc})")
            self.indent -= 1
            self.emit("}()")
        self.stmts(node.body, scope)
        self.indent -= 1
        self.emit("}()")
        if node.orelse:
            # 💡 例外なく終わった場合だけ実行する
            self.emit(f"if !{handled} {{")
            self.indent += 1
            self.stmts(node.orelse, scope)
            self.indent -= 1
            self.emit("}")

    def stmt_With(self, node, scope):
        # 💡 入れ子のwithへ展開する
        if len(node.items) > 1:
            first = ast.With(items=node.items[:1], body=[
                ast.With(items=node.items[1:], body=node.body)])
            self.stmt_With(first, scope)
            return
        item = node.items[0]
        mgr = self.new_temp("mgr")
        self.emit(f"{mgr} := {self.expr(item.context_expr, scope)}")
        entered = self.new_temp("entered")
        self.emit(f"{entered} := pyWithEnter({mgr})")
        self.emit(f"_ = {entered}")
        if item.optional_vars is not None:
            self.assign(item.optional_vars, entered, scope)
        exc = self.new_temp("exc")
        self.emit("func() {")
        self.indent += 1
        self.emit("defer func() {")
        self.indent += 1
        self.emit(f"{exc} := recover()")
        self.emit(f"if {exc} == nil {{")
        self.indent += 1
        self.emit(f"pyWithExit({mgr}, nil)")
        self.emit("return")
        self.indent -= 1
        self.emit("}")
        self.emit(f"if pyIsExc({exc}) && pyWithExit({mgr}, {exc}) {{")
        self.indent += 1
        self.emit("return")
        self.indent -= 1
        self.emit("}")
        self.emit(f"if !pyIsExc({exc}) {{ pyWithExit({mgr}, nil) }}")
        self.emit(f"panic({exc})")
        self.indent -= 1
        self.emit("}()")
        self.stmts(node.body, scope)
        self.indent -= 1
        self.emit("}()")

    def stmt_Raise(self, node, scope):
        if node.exc is None:
            self.emit("pyReraise()")
        else:
            self.emit(f"pyRaise({self.expr(node.exc, scope)})")

    def stmt_Assert(self, node, scope):
        msg = self.expr(node.msg, scope) if node.msg else "nil"
        self.emit(f"pyAssert(pyTruthy({self.expr(node.test, scope)}), {msg})")

    def stmt_Delete(self, node, scope):
        for target in node.targets:
            if isinstance(target, ast.Subscript):
                obj = self.expr(target.value, scope)
                idx = self.subscript_index(target.slice, scope)
                self.emit(f"pyDelItem({obj}, {idx})")
            elif isinstance(target, ast.Attribute):
                obj = self.expr(target.value, scope)
                self.emit(f"pyDelAttr({obj}, {go_str(target.attr)})")
            elif isinstance(target, ast.Name):
                self.store_name(target.id, "pyUnbound", scope)

    def stmt_Import(self, node, scope):
        for alias in node.names:
            top = alias.name.split(".")[0]
            if alias.asname:
                value = f"pyModuleOf({go_str(alias.name)})"
                self.store_name(alias.asname, value, scope)
            else:
                value = f"pyModuleOf({go_str(top)})"
                self.store_name(top, value, scope)

    def stmt_ImportFrom(self, node, scope):
        if node.level > 0:
            # 💡 相対importは同じパッケージのモジュール
            mod = node.module
            for alias in node.names:
                if mod is None:
                    # 💡 from . import x（__init__の名前かサブモジュール）
                    if alias.name in INIT_NAMES:
                        value = self.cross_module("__init__", alias.name)
                    else:
                        value = self.cross_module(alias.name, None)
                else:
                    value = self.cross_module(mod, alias.name)
                self.store_name(alias.asname or alias.name, value, scope)
        else:
            for alias in node.names:
                if alias.name == "*":
                    continue
                # 💡 型注釈用の名前は使われないため目印を入れる
                if node.module in ("collections.abc", "typing",
                                   "dataclasses", "enum"):
                    if alias.name in ("dataclass", "Enum", "auto"):
                        value = f"pyBuiltin({go_str(alias.name)})" \
                            if False else "nil"
                    else:
                        value = "nil"
                else:
                    value = (f"pyAttr(pyModuleOf({go_str(node.module)}), "
                             f"{go_str(alias.name)})")
                self.store_name(alias.asname or alias.name, value, scope)

    def cross_module(self, mod, name):
        prefix = "asl_" + ("init" if mod == "__init__" else mod) + "_"
        if name is None:
            return f"pyModuleOf({go_str('asl.' + mod)})"
        return f"pyLoadGlobal({prefix}{name}, {go_str(name)})"

    def stmt_FunctionDef(self, node, scope):
        value = self.function_value(node, scope)
        self.store_name(node.name, value, scope)

    def stmt_ClassDef(self, node, scope):
        value = self.class_value(node, scope)
        self.store_name(node.name, value, scope)

    # 📌 代入先
    def assign(self, target, value, scope):
        if isinstance(target, ast.Name):
            self.store_name(target.id, value, scope)
        elif isinstance(target, ast.Attribute):
            obj = self.expr(target.value, scope)
            self.emit(f"pySetAttr({obj}, {go_str(target.attr)}, {value})")
        elif isinstance(target, ast.Subscript):
            obj = self.expr(target.value, scope)
            idx = self.subscript_index(target.slice, scope)
            self.emit(f"pySetItem({obj}, {idx}, {value})")
        elif isinstance(target, (ast.Tuple, ast.List)):
            starred = [i for i, e in enumerate(target.elts)
                       if isinstance(e, ast.Starred)]
            tmp = self.new_temp("unpack")
            if starred:
                idx = starred[0]
                before = idx
                after = len(target.elts) - idx - 1
                self.emit(f"{tmp} := pyUnpackStar({value}, {before}, {after})")
                for i, elt in enumerate(target.elts):
                    self.assign(elt.value if isinstance(elt, ast.Starred)
                                else elt, f"{tmp}[{i}]", scope)
            else:
                self.emit(f"{tmp} := pyUnpack({value}, {len(target.elts)})")
                for i, elt in enumerate(target.elts):
                    self.assign(elt, f"{tmp}[{i}]", scope)
        elif isinstance(target, ast.Starred):
            self.assign(target.value, value, scope)
        else:
            raise NotImplementedError(f"assign {type(target).__name__}")

    def store_name(self, name, value, scope):
        kind, found = scope.lookup(name)
        if kind == "local":
            self.emit(f"v_{name} = {value}")
        elif kind == "class":
            self.emit(f"{found.class_vars_name}[{go_str(name)}] = {value}")
        else:
            # 💡 グローバル（未宣言でもモジュール変数として扱う）
            if name not in self.module_scope.locals:
                self.module_scope.locals.add(name)
            self.emit(f"{self.global_name(name)} = {value}")

    def load_name(self, name, scope):
        if name == "__name__":
            return "__name__"
        kind, found = scope.lookup(name)
        if kind == "local":
            if name in found.params:
                return f"v_{name}"
            return f"pyLoadLocal(v_{name}, {go_str(name)})"
        if kind == "class":
            return f"{found.class_vars_name}[{go_str(name)}]"
        if kind == "global":
            return (f"pyLoadGlobal({self.global_name(name)}, "
                    f"{go_str(name)})")
        return f"pyBuiltin({go_str(name)})"

    # 📌 関数
    def function_value(self, node, scope, self_name=None,
                       class_name=None):
        """💡 関数定義をGoのクロージャ式にする"""
        args = node.args
        params = [a.arg for a in args.posonlyargs + args.args]
        kwonly = [a.arg for a in args.kwonlyargs]
        defaults = [self.expr(d, scope) for d in args.defaults]
        kw_defaults = [
            self.expr(d, scope) if d is not None else "pyNoDefault"
            for d in args.kw_defaults
        ]
        fn_scope = Scope("function", scope)
        fn_scope.locals = collect_locals(node.body, params + kwonly)
        fn_scope.params = set(params + kwonly)
        fn_scope.class_name = class_name
        fn_scope.self_name = self_name
        # 💡 本体を別バッファへ生成する
        saved_lines, saved_indent = self.lines, self.indent
        self.lines, self.indent = [], 0
        self.emit("func(args []any, kwargs map[string]any) any {")
        self.indent += 1
        self.emit("defer pyEnter()()")
        bound = self.new_temp("bound")
        self.emit(
            f"{bound} := pyBind({go_str(node.name)}, "
            f"[]string{{{', '.join(go_str(p) for p in params)}}}, "
            f"[]any{{{', '.join(defaults)}}}, "
            f"[]string{{{', '.join(go_str(p) for p in kwonly)}}}, "
            f"[]any{{{', '.join(kw_defaults)}}}, args, kwargs)")
        self.emit(f"_ = {bound}")
        for i, p in enumerate(params + kwonly):
            self.emit(f"v_{p} := {bound}[{i}]")
        for name in sorted(fn_scope.locals - fn_scope.params):
            self.emit(f"var v_{name} any = pyUnbound")
        for name in sorted(fn_scope.locals):
            self.emit(f"_ = v_{name}")
        self.emit("return pyRunFunc(func() {")
        self.indent += 1
        self.stmts(node.body, fn_scope)
        self.indent -= 1
        self.emit("})")
        self.indent -= 1
        self.emit("}")
        body = "\n".join(self.lines)
        self.lines, self.indent = saved_lines, saved_indent
        return f"&pyFunc{{name: {go_str(node.name)}, fn: {body}}}"

    def method_value(self, node, scope, kind, class_name):
        """💡 メソッド定義をpyMethodにする"""
        args = node.args
        params = [a.arg for a in args.posonlyargs + args.args]
        kwonly = [a.arg for a in args.kwonlyargs]
        defaults = [self.expr(d, scope) for d in args.defaults]
        kw_defaults = [
            self.expr(d, scope) if d is not None else "pyNoDefault"
            for d in args.kw_defaults
        ]
        fn_scope = Scope("function", scope)
        fn_scope.locals = collect_locals(node.body, params + kwonly)
        fn_scope.params = set(params + kwonly)
        fn_scope.class_name = class_name
        fn_scope.self_name = params[0] if params and kind != "static" \
            else None
        saved_lines, saved_indent = self.lines, self.indent
        self.lines, self.indent = [], 0
        self.emit("&pyMethod{kind: " + go_str(kind) +
                  ", fn: func(self any, args []any, "
                  "kwargs map[string]any) any {")
        self.indent += 1
        self.emit("defer pyEnter()()")
        if kind == "static":
            bind_params = params
            bind_args = "args"
        else:
            bind_params = params[1:]
            self.emit(f"v_{params[0]} := self")
            bind_args = "args"
        bound = self.new_temp("bound")
        self.emit(
            f"{bound} := pyBind({go_str(node.name)}, "
            f"[]string{{{', '.join(go_str(p) for p in bind_params)}}}, "
            f"[]any{{{', '.join(defaults)}}}, "
            f"[]string{{{', '.join(go_str(p) for p in kwonly)}}}, "
            f"[]any{{{', '.join(kw_defaults)}}}, {bind_args}, kwargs)")
        self.emit(f"_ = {bound}")
        for i, p in enumerate(bind_params + kwonly):
            self.emit(f"v_{p} := {bound}[{i}]")
        for name in sorted(fn_scope.locals - fn_scope.params):
            self.emit(f"var v_{name} any = pyUnbound")
        for name in sorted(fn_scope.locals):
            self.emit(f"_ = v_{name}")
        self.emit("return pyRunFunc(func() {")
        self.indent += 1
        self.stmts(node.body, fn_scope)
        self.indent -= 1
        self.emit("})")
        self.indent -= 1
        self.emit("}}")
        body = "\n".join(self.lines)
        self.lines, self.indent = saved_lines, saved_indent
        return body

    # 📌 クラス
    def class_value(self, node, scope):
        decorators = [ast.unparse(d) for d in node.decorator_list]
        is_dataclass = any(d.startswith("dataclass") for d in decorators)
        frozen = any("frozen=True" in d for d in decorators)
        bases = [self.expr(b, scope) for b in node.bases]
        is_enum = any(isinstance(b, ast.Name) and b.id == "Enum"
                      for b in node.bases)
        class_scope = Scope("class", scope)
        class_scope.locals = collect_locals(node.body)
        class_scope.class_vars_name = self.new_temp("classVars")
        methods = []
        fields = []
        defaults = []
        enum_members = []
        # 💡 クラス本体の文（代入など）は初期化時に実行する
        saved_lines, saved_indent = self.lines, self.indent
        self.lines, self.indent = [], 0
        for stmt in node.body:
            if isinstance(stmt, ast.FunctionDef):
                decs = [ast.unparse(d) for d in stmt.decorator_list]
                kind = "instance"
                if "staticmethod" in decs:
                    kind = "static"
                elif "classmethod" in decs:
                    kind = "class"
                methods.append(
                    f"{go_str(stmt.name)}: " +
                    self.method_value(stmt, class_scope, kind, node.name))
            elif isinstance(stmt, ast.AnnAssign) and \
                    isinstance(stmt.target, ast.Name):
                fields.append(stmt.target.id)
                if stmt.value is not None:
                    defaults.append(
                        f"{go_str(stmt.target.id)}: " +
                        self.expr(stmt.value, class_scope))
            elif isinstance(stmt, ast.Assign) and is_enum:
                for target in stmt.targets:
                    if isinstance(target, ast.Name):
                        enum_members.append(target.id)
            elif isinstance(stmt, ast.Expr) and \
                    isinstance(stmt.value, ast.Constant):
                continue
            else:
                self.stmt(stmt, class_scope)
        class_body = self.lines
        self.lines, self.indent = saved_lines, saved_indent
        tmp = self.new_temp("class")
        self.emit(f"{class_scope.class_vars_name} := map[string]any{{}}")
        self.emit(f"{tmp} := pyMakeClass({go_str(node.name)}, "
                  f"[]any{{{', '.join(bases)}}}, "
                  f"map[string]*pyMethod{{{', '.join(methods)}}}, "
                  f"{class_scope.class_vars_name})")
        for line in class_body:
            self.emit(line)
        if is_dataclass:
            self.emit(
                f"pyMakeDataclass({tmp}, "
                f"[]string{{{', '.join(go_str(f) for f in fields)}}}, "
                f"map[string]any{{{', '.join(defaults)}}}, "
                f"{'true' if frozen else 'false'})")
        if is_enum:
            self.emit(
                f"pyMakeEnum({tmp}, "
                f"[]string{{{', '.join(go_str(m) for m in enum_members)}}})")
        return tmp

    # 📌 式
    def expr(self, node, scope):
        method = getattr(self, "expr_" + type(node).__name__, None)
        if method is None:
            raise NotImplementedError(
                f"{self.module}:{node.lineno} expr {type(node).__name__}")
        return method(node, scope)

    def expr_Constant(self, node, scope):
        v = node.value
        if v is None:
            return "nil"
        if v is True:
            return "true"
        if v is False:
            return "false"
        if isinstance(v, str):
            return go_str(v)
        if isinstance(v, bytes):
            return "[]byte(" + go_str(v.decode("latin-1")) + ")"
        if isinstance(v, int):
            if -(2**62) < v < 2**62:
                return f"pyInt({v})"
            return f"pyIntStr({go_str(str(v))})"
        if isinstance(v, float):
            if v != v:
                return "pyFloatNaN"
            if v == float("inf"):
                return "pyFloatInf"
            if v == float("-inf"):
                return "(-pyFloatInf)"
            return repr(v)
        if v is Ellipsis:
            return "pyBuiltin(\"Ellipsis\")"
        raise NotImplementedError(f"constant {v!r}")

    def expr_Name(self, node, scope):
        return self.load_name(node.id, scope)

    def expr_Attribute(self, node, scope):
        return (f"pyAttr({self.expr(node.value, scope)}, "
                f"{go_str(node.attr)})")

    def subscript_index(self, node, scope):
        if isinstance(node, ast.Slice):
            lower = self.expr(node.lower, scope) if node.lower else "nil"
            upper = self.expr(node.upper, scope) if node.upper else "nil"
            step = self.expr(node.step, scope) if node.step else "nil"
            return f"&pySlice{{start: {lower}, stop: {upper}, step: {step}}}"
        return self.expr(node, scope)

    def expr_Subscript(self, node, scope):
        return (f"pySubscript({self.expr(node.value, scope)}, "
                f"{self.subscript_index(node.slice, scope)})")

    def expr_Call(self, node, scope):
        # 💡 super()の特別扱い
        if isinstance(node.func, ast.Name) and node.func.id == "super" \
                and not node.args:
            kind, _ = scope.lookup("super")
            if kind == "builtin" and scope.class_name:
                return (f"pySuperOf({self.load_name(scope.class_name, scope)}, "
                        f"v_{scope.self_name})")
        fn = self.expr(node.func, scope)
        if any(isinstance(a, ast.Starred) for a in node.args):
            parts = []
            for a in node.args:
                if isinstance(a, ast.Starred):
                    parts.append(f"pyStarArg({self.expr(a.value, scope)})")
                else:
                    parts.append(f"pyArg({self.expr(a, scope)})")
            args = f"pyArgList({', '.join(parts)})"
        elif node.args:
            args = ("[]any{" +
                    ", ".join(self.expr(a, scope) for a in node.args) + "}")
        else:
            args = "nil"
        if node.keywords:
            pairs = []
            for kw in node.keywords:
                if kw.arg is None:
                    pairs.append("nil")
                    pairs.append(self.expr(kw.value, scope))
                else:
                    pairs.append(go_str(kw.arg))
                    pairs.append(self.expr(kw.value, scope))
            kwargs = f"pyKwargs({', '.join(pairs)})"
        else:
            kwargs = "nil"
        return f"pyCall({fn}, {args}, {kwargs})"

    def expr_BinOp(self, node, scope):
        op = BINOPS[type(node.op)]
        return (f"pyBinOp({go_str(op)}, {self.expr(node.left, scope)}, "
                f"{self.expr(node.right, scope)})")

    def expr_UnaryOp(self, node, scope):
        if isinstance(node.op, ast.Not):
            return f"(!pyTruthy({self.expr(node.operand, scope)}))"
        op = {ast.USub: "-", ast.UAdd: "+", ast.Invert: "~"}[type(node.op)]
        return f"pyUnary({go_str(op)}, {self.expr(node.operand, scope)})"

    def expr_BoolOp(self, node, scope):
        values = node.values
        result = self.expr(values[-1], scope)
        for value in reversed(values[:-1]):
            helper = "pyAnd" if isinstance(node.op, ast.And) else "pyOr"
            result = (f"{helper}({self.expr(value, scope)}, "
                      f"func() any {{ return {result} }})")
        return result

    def expr_IfExp(self, node, scope):
        return (f"pyCond(pyTruthy({self.expr(node.test, scope)}), "
                f"func() any {{ return {self.expr(node.body, scope)} }}, "
                f"func() any {{ return {self.expr(node.orelse, scope)} }})")

    def compare_one(self, op, left, right):
        name = CMPOPS[type(op)]
        if name == "==":
            return f"pyEq({left}, {right})"
        if name == "!=":
            return f"(!pyEq({left}, {right}))"
        if name == "in":
            return f"pyContains({right}, {left})"
        if name == "not in":
            return f"(!pyContains({right}, {left}))"
        if name == "is":
            return f"pyIs({left}, {right})"
        if name == "is not":
            return f"(!pyIs({left}, {right}))"
        return f"pyCompareOp({go_str(name)}, {left}, {right})"

    def expr_Compare(self, node, scope):
        if len(node.ops) == 1:
            return self.compare_one(
                node.ops[0], self.expr(node.left, scope),
                self.expr(node.comparators[0], scope))
        # 💡 連鎖比較は中間値を一度だけ評価する
        saved_lines, saved_indent = self.lines, self.indent
        self.lines, self.indent = [], 0
        self.emit("func() bool {")
        self.indent += 1
        prev = self.new_temp("cmp")
        self.emit(f"{prev} := {self.expr(node.left, scope)}")
        for op, comparator in zip(node.ops, node.comparators, strict=True):
            cur = self.new_temp("cmp")
            self.emit(f"{cur} := {self.expr(comparator, scope)}")
            self.emit(f"if !{self.compare_one(op, prev, cur)} "
                      f"{{ return false }}")
            prev = cur
        self.emit("return true")
        self.indent -= 1
        self.emit("}()")
        body = "\n".join(self.lines)
        self.lines, self.indent = saved_lines, saved_indent
        return body

    def expr_List(self, node, scope):
        if any(isinstance(e, ast.Starred) for e in node.elts):
            parts = []
            for e in node.elts:
                if isinstance(e, ast.Starred):
                    parts.append(f"pyStarArg({self.expr(e.value, scope)})")
                else:
                    parts.append(f"pyArg({self.expr(e, scope)})")
            return f"&pyList{{items: pyArgList({', '.join(parts)})}}"
        items = ", ".join(self.expr(e, scope) for e in node.elts)
        return f"&pyList{{items: []any{{{items}}}}}"

    def expr_Tuple(self, node, scope):
        if any(isinstance(e, ast.Starred) for e in node.elts):
            parts = []
            for e in node.elts:
                if isinstance(e, ast.Starred):
                    parts.append(f"pyStarArg({self.expr(e.value, scope)})")
                else:
                    parts.append(f"pyArg({self.expr(e, scope)})")
            return f"&pyTuple{{items: pyArgList({', '.join(parts)})}}"
        items = ", ".join(self.expr(e, scope) for e in node.elts)
        return f"&pyTuple{{items: []any{{{items}}}}}"

    def expr_Set(self, node, scope):
        items = ", ".join(self.expr(e, scope) for e in node.elts)
        return f"pySetLiteral({items})"

    def expr_Dict(self, node, scope):
        pairs = []
        for key, value in zip(node.keys, node.values, strict=True):
            if key is None:
                pairs.append("nil")
            else:
                pairs.append(self.expr(key, scope))
            pairs.append(self.expr(value, scope))
        return f"pyDictLiteral({', '.join(pairs)})"

    def expr_Starred(self, node, scope):
        return self.expr(node.value, scope)

    def expr_JoinedStr(self, node, scope):
        parts = []
        for value in node.values:
            if isinstance(value, ast.Constant):
                if value.value:
                    parts.append(go_str(value.value))
            else:
                parts.append(self.expr(value, scope))
        if not parts:
            return '""'
        if len(parts) == 1:
            return parts[0]
        return f"pyFStr({', '.join(parts)})"

    def expr_FormattedValue(self, node, scope):
        conversion = {115: "s", 114: "r", 97: "a"}.get(
            node.conversion, "")
        spec = ""
        if node.format_spec is not None:
            # 💡 書式指定内の式も評価する
            spec_expr = self.expr(node.format_spec, scope)
            return (f"pyFStrValue({self.expr(node.value, scope)}, "
                    f"{ord(conversion) if conversion else 0}, {spec_expr})")
        return (f"pyFStrValue({self.expr(node.value, scope)}, "
                f"{ord(conversion) if conversion else 0}, {go_str(spec)})")

    def expr_Lambda(self, node, scope):
        fake = ast.FunctionDef(
            name="<lambda>", args=node.args,
            body=[ast.Return(value=node.body)],
            decorator_list=[], returns=None)
        return self.function_value(fake, scope)

    def expr_NamedExpr(self, node, scope):
        # 💡 代入して値を返す
        value = self.expr(node.value, scope)
        tmp = self.new_temp("walrus")
        # 💡 式の中なのでクロージャで包む
        saved_lines, saved_indent = self.lines, self.indent
        self.lines, self.indent = [], 0
        self.emit("func() any {")
        self.indent += 1
        self.emit(f"{tmp} := {value}")
        self.assign(node.target, tmp, scope)
        self.emit(f"return {tmp}")
        self.indent -= 1
        self.emit("}()")
        body = "\n".join(self.lines)
        self.lines, self.indent = saved_lines, saved_indent
        return body

    def comprehension_scope(self, node, scope):
        comp_scope = Scope("comprehension", scope)
        for gen in node.generators:
            for name_node in ast.walk(gen.target):
                if isinstance(name_node, ast.Name):
                    comp_scope.locals.add(name_node.id)
        return comp_scope

    def expr_ListComp(self, node, scope):
        return self.eager_comp(node, scope, "list")

    def expr_SetComp(self, node, scope):
        return self.eager_comp(node, scope, "set")

    def expr_DictComp(self, node, scope):
        return self.eager_comp(node, scope, "dict")

    def eager_comp(self, node, scope, kind):
        comp_scope = self.comprehension_scope(node, scope)
        saved_lines, saved_indent = self.lines, self.indent
        self.lines, self.indent = [], 0
        self.emit("func() any {")
        self.indent += 1
        for name in sorted(comp_scope.locals):
            self.emit(f"var v_{name} any = pyUnbound")
            self.emit(f"_ = v_{name}")
        if kind == "dict":
            self.emit("result := pyNewDict()")
        elif kind == "set":
            self.emit("var items []any")
        else:
            self.emit("var items []any")
        self.comp_loops(node, scope, comp_scope, 0, kind)
        if kind == "dict":
            self.emit("return result")
        elif kind == "set":
            self.emit("return pyToSet(items)")
        else:
            self.emit("return &pyList{items: items}")
        self.indent -= 1
        self.emit("}()")
        body = "\n".join(self.lines)
        self.lines, self.indent = saved_lines, saved_indent
        return body

    def comp_loops(self, node, scope, comp_scope, index, kind):
        if index >= len(node.generators):
            if kind == "dict":
                self.emit(
                    f"pyDictSet(result, {self.expr(node.key, comp_scope)}, "
                    f"{self.expr(node.value, comp_scope)})")
            else:
                self.emit(
                    f"items = append(items, {self.expr(node.elt, comp_scope)})")
            return
        gen = node.generators[index]
        # 💡 最外の反復対象は外側のスコープで評価する
        iter_scope = scope if index == 0 else comp_scope
        it = self.new_temp("iter")
        self.emit(f"{it} := pyIterate({self.expr(gen.iter, iter_scope)})")
        self.emit("for {")
        self.indent += 1
        item = self.new_temp("item")
        ok = self.new_temp("ok")
        self.emit(f"{item}, {ok} := {it}.next()")
        self.emit(f"if !{ok} {{ break }}")
        self.assign(gen.target, item, comp_scope)
        for cond in gen.ifs:
            self.emit(f"if pyTruthy({self.expr(cond, comp_scope)}) {{")
            self.indent += 1
        self.comp_loops(node, scope, comp_scope, index + 1, kind)
        for _ in gen.ifs:
            self.indent -= 1
            self.emit("}")
        self.indent -= 1
        self.emit("}")

    def expr_GeneratorExp(self, node, scope):
        """💡 遅延評価のイテレータにする（any/allの短絡を守る）"""
        comp_scope = self.comprehension_scope(node, scope)
        saved_lines, saved_indent = self.lines, self.indent
        self.lines, self.indent = [], 0
        self.emit("func() any {")
        self.indent += 1
        for name in sorted(comp_scope.locals):
            self.emit(f"var v_{name} any = pyUnbound")
            self.emit(f"_ = v_{name}")
        levels = len(node.generators)
        for i in range(levels):
            self.emit(f"var it{i} *pyIter")
            self.emit(f"innerActive{i} := false")
            self.emit(f"_ = innerActive{i}")
        # 💡 最外の反復対象は生成時に評価する
        self.emit(f"it0 = pyIterate({self.expr(node.generators[0].iter, scope)})")
        self.emit("done := false")
        self.emit("var pull func(level int) (any, bool)")
        self.emit("pull = func(level int) (any, bool) {")
        self.indent += 1
        self.emit("switch level {")
        for level in range(levels):
            gen = node.generators[level]
            self.emit(f"case {level}:")
            self.indent += 1
            self.emit("for {")
            self.indent += 1
            if level < levels - 1:
                # 💡 内側が残っていれば先にそちらを進める
                self.emit(f"if innerActive{level} {{")
                self.indent += 1
                value = self.new_temp("value")
                found = self.new_temp("found")
                self.emit(f"{value}, {found} := pull({level + 1})")
                self.emit(f"if {found} {{ return {value}, true }}")
                self.emit(f"innerActive{level} = false")
                self.indent -= 1
                self.emit("}")
            if level > 0:
                self.emit(f"if it{level} == nil {{")
                self.indent += 1
                self.emit(f"it{level} = pyIterate("
                          f"{self.expr(gen.iter, comp_scope)})")
                self.indent -= 1
                self.emit("}")
            item = self.new_temp("item")
            ok = self.new_temp("ok")
            self.emit(f"{item}, {ok} := it{level}.next()")
            self.emit(f"if !{ok} {{")
            self.indent += 1
            self.emit(f"it{level} = nil")
            self.emit("return nil, false")
            self.indent -= 1
            self.emit("}")
            self.assign(gen.target, item, comp_scope)
            conds = " && ".join(
                f"pyTruthy({self.expr(c, comp_scope)})" for c in gen.ifs)
            if conds:
                self.emit(f"if !({conds}) {{ continue }}")
            if level == levels - 1:
                self.emit(f"return {self.expr(node.elt, comp_scope)}, true")
            else:
                self.emit(f"innerActive{level} = true")
                value = self.new_temp("value")
                found = self.new_temp("found")
                self.emit(f"{value}, {found} := pull({level + 1})")
                self.emit(f"if {found} {{ return {value}, true }}")
                self.emit(f"innerActive{level} = false")
            self.indent -= 1
            self.emit("}")
            self.indent -= 1
        self.emit("}")
        self.emit("return nil, false")
        self.indent -= 1
        self.emit("}")
        self.emit("return &pyIter{next: func() (any, bool) {")
        self.indent += 1
        self.emit("if done { return nil, false }")
        self.emit("value, ok := pull(0)")
        self.emit("if !ok { done = true }")
        self.emit("return value, ok")
        self.indent -= 1
        self.emit("}}")
        self.indent -= 1
        self.emit("}()")
        body = "\n".join(self.lines)
        self.lines, self.indent = saved_lines, saved_indent
        return body


INIT_NAMES = set()


def main():
    init_tree = ast.parse((SRC / "__init__.py").read_text(
        encoding="utf-8"))
    INIT_NAMES.update(collect_locals(init_tree.body))
    for module in MODULES:
        path = SRC / (module + ".py")
        tree = ast.parse(path.read_text(encoding="utf-8"))
        gen = Generator(module, tree)
        out_name = "gen_" + ("init" if module == "__init__" else module) \
            + ".go"
        (OUT / out_name).write_text(gen.generate(), encoding="utf-8")
        print("generated", out_name)
    return 0


if __name__ == "__main__":
    sys.exit(main())
