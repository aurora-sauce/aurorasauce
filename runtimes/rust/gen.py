#!/usr/bin/env python3
"""📌 Python版（src/asl）をRustへ機械変換する生成器

手作業で1,979種の組み込みを移植する代わりに、挙動の正である
Python版ソースそのものを、標準ライブラリのみのRustランタイム
（src/*.rs）の上で動くRustコード（src/gen_*.rs）へ変換する。
Python版を直したら、このスクリプトで再生成する。

使い方: python3 runtimes/rust/gen.py
"""

import ast
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
SRC = ROOT / "src" / "asl"
OUT = pathlib.Path(__file__).resolve().parent / "src"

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


def rust_str(s):
    """💡 Rustの文字列リテラルにする"""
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
        elif (
            o < 0x20
            or o == 0x7F
            or o in (0xFEFF, 0x200B, 0x200C, 0x200D, 0x2060)
            or 0x202A <= o <= 0x202E
        ):
            out.append(f"\\u{{{o:x}}}")
        else:
            out.append(ch)
    return '"' + "".join(out) + '"'


class Scope:
    """💡 名前解決のスコープ（module / class / function / comprehension）"""

    def __init__(self, kind, parent=None):
        self.kind = kind
        self.parent = parent
        self.locals = set()
        self.params = set()
        self.class_name = None
        self.self_name = None
        self.class_vars_name = "class_vars"

    def lookup(self, name):
        """💡 (種別, スコープ) を返す"""
        scope = self
        while scope is not None:
            if scope.kind in ("function", "comprehension"):
                if name in scope.locals:
                    return ("local", scope)
            elif scope.kind == "class":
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


def loop_crosses_try_with(stmts):
    """💡 ループ内のbreak/continueがtry/with境界を越えるか判定する"""
    def visit(nodes, in_boundary):
        for node in nodes:
            if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef,
                                 ast.ClassDef)):
                continue
            if isinstance(node, (ast.Break, ast.Continue)):
                if in_boundary:
                    return True
            elif isinstance(node, (ast.For, ast.AsyncFor, ast.While)):
                # 💡 内側ループ自身のbreak/continueは外側へ影響しない
                continue
            elif isinstance(node, ast.Try):
                if visit(node.body, True):
                    return True
                for handler in node.handlers:
                    if visit(handler.body, True):
                        return True
                if visit(node.orelse, in_boundary or bool(node.finalbody)):
                    return True
                if visit(node.finalbody, in_boundary):
                    return True
            elif isinstance(node, (ast.With, ast.AsyncWith)):
                if visit(node.body, True):
                    return True
            else:
                for child in ast.iter_child_nodes(node):
                    if isinstance(child, ast.stmt) and visit(
                        [child], in_boundary
                    ):
                        return True
        return False

    return visit(stmts, False)


def func_needs_signal(stmts):
    """💡 関数内のreturnがtry/withまたはsignalループ境界を越えるか判定する"""
    def visit(nodes, in_boundary):
        for node in nodes:
            if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef,
                                 ast.ClassDef)):
                continue
            if isinstance(node, ast.Return):
                if in_boundary:
                    return True
            elif isinstance(node, (ast.For, ast.AsyncFor, ast.While)):
                loop_boundary = in_boundary or loop_crosses_try_with(node.body)
                if visit(node.body, loop_boundary):
                    return True
                if visit(node.orelse, in_boundary):
                    return True
            elif isinstance(node, ast.Try):
                if visit(node.body, True):
                    return True
                for handler in node.handlers:
                    if visit(handler.body, True):
                        return True
                if visit(node.orelse, in_boundary or bool(node.finalbody)):
                    return True
                if visit(node.finalbody, in_boundary):
                    return True
            elif isinstance(node, (ast.With, ast.AsyncWith)):
                if visit(node.body, True):
                    return True
            else:
                for child in ast.iter_child_nodes(node):
                    if isinstance(child, ast.stmt) and visit(
                        [child], in_boundary
                    ):
                        return True
        return False

    return visit(stmts, False)


class Generator:
    def __init__(self, module_name, tree):
        self.module = module_name
        self.tree = tree
        self.lines = []
        self.indent = 0
        self.temp = 0
        self.temps_defined = set()
        self.module_scope = Scope("module")
        self.module_scope.locals = collect_locals(tree.body)
        self.prefix = ("init" if module_name == "__init__" else module_name)
        self._in_direct_func = False
        self._loop_mode = "signal"
        self._loop_broke_var = None

    def emit(self, line=""):
        self.lines.append("    " * self.indent + line if line else "")

    def new_temp(self, hint="tmp"):
        self.temp += 1
        name = f"t{self.temp}_{hint}"
        self.temps_defined.add(name)
        return name

    def global_key(self, name):
        return f"{self.prefix}.{name}"

    # 📌 クロージャの捕捉
    def free_cells(self, nodes, scope):
        """💡 式・文が外側スコープから読むローカルセル名を集める"""
        found = []

        def visit(node, bound):
            if isinstance(node, (ast.FunctionDef, ast.Lambda)):
                for d in node.args.defaults + node.args.kw_defaults:
                    if d is not None:
                        visit(d, bound)
                inner = set(bound)
                inner.update(a.arg for a in
                             node.args.posonlyargs + node.args.args +
                             node.args.kwonlyargs)
                if isinstance(node, ast.FunctionDef):
                    inner.update(collect_locals(node.body))
                    for stmt in node.body:
                        visit(stmt, inner)
                else:
                    visit(node.body, inner)
                return
            if isinstance(node, (ast.ListComp, ast.SetComp, ast.DictComp,
                                 ast.GeneratorExp)):
                inner = set(bound)
                for i, gen in enumerate(node.generators):
                    visit(gen.iter, bound if i == 0 else inner)
                    for sub in ast.walk(gen.target):
                        if isinstance(sub, ast.Name):
                            inner.add(sub.id)
                    for cond in gen.ifs:
                        visit(cond, inner)
                if isinstance(node, ast.DictComp):
                    visit(node.key, inner)
                    visit(node.value, inner)
                else:
                    visit(node.elt, inner)
                return
            if isinstance(node, ast.Name):
                if node.id not in bound:
                    kind, _ = scope.lookup(node.id)
                    if kind == "local" and f"v_{node.id}" not in found:
                        found.append(f"v_{node.id}")
                return
            for child in ast.iter_child_nodes(node):
                visit(child, bound)

        for node in nodes:
            if node is not None:
                visit(node, set())
        return found

    def wrap_captures(self, body, nodes, scope, temps_before):
        """💡 捕捉するセル・一時変数を複製してからクロージャを作る"""
        captures = self.free_cells(nodes, scope)
        # 💡 生成コード内で参照されるセルも捕捉する（内側クロージャの複製行など）
        for name in sorted(set(re.findall(r"\bv_[a-z_][a-z0-9_]*\b", body))):
            if name in captures:
                continue
            if f"let {name} = cell(" in body:
                continue
            kind, _ = scope.lookup(name[2:])
            if kind == "local":
                captures.append(name)
        for name in sorted(set(re.findall(r"\bt\d+_[a-z_]+\b", body))):
            # 💡 クロージャ内部で定義される一時変数は捕捉しない
            if f"let {name}" in body or f"let mut {name}" in body:
                continue
            if name in temps_before and name not in captures:
                captures.append(name)
        if not captures:
            return body
        clones = " ".join(f"let {name} = {name}.clone();" for name in captures)
        return "{ " + clones + " " + body + " }"

    # 📌 モジュール全体
    def generate(self):
        self.emit("// 📌 生成コード: src/asl/" + self.module +
                  ".py から gen.py で変換（手編集しない）")
        allows = [
            "unused_variables",
            "unused_mut",
            "dead_code",
        ]
        # 💡 gen__evaluator_* は main.rs の mod 宣言側で non_snake_case を許可済み
        if not self.module.startswith("_"):
            allows.append("non_snake_case")
        allows.extend([
            "clippy::type_complexity",
            "clippy::never_loop",
            "clippy::needless_return",
        ])
        self.emit(f"#![allow({', '.join(allows)})]")
        self.emit("use crate::*;")
        self.emit()
        init_name = "asl_init_" + self.prefix
        self.emit(f"pub fn {init_name}() {{")
        self.indent += 1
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
            self.emit("let _ = ();")
        for stmt in body:
            self.stmt(stmt, scope)

    def stmt_Expr(self, node, scope):
        if isinstance(node.value, ast.Constant) and \
                isinstance(node.value.value, str):
            return
        self.emit(f"let _ = {self.expr(node.value, scope)};")

    def stmt_Pass(self, node, scope):
        self.emit("let _ = ();")

    def stmt_Return(self, node, scope):
        value = self.expr(node.value, scope) if node.value else "v_none()"
        if self._in_direct_func:
            self.emit(f"return {value};")
        else:
            self.emit(f"signal_return({value});")

    def stmt_Break(self, node, scope):
        if self._loop_mode == "direct":
            if self._loop_broke_var:
                self.emit(f"{self._loop_broke_var} = true;")
            self.emit("break;")
        else:
            self.emit("signal_break();")

    def stmt_Continue(self, node, scope):
        if self._loop_mode == "direct":
            self.emit("continue;")
        else:
            self.emit("signal_continue();")

    def stmt_Assign(self, node, scope):
        value = self.expr(node.value, scope)
        if len(node.targets) > 1:
            tmp = self.new_temp("assign")
            self.emit(f"let {tmp} = {value};")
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
                            f"py_aug_assign({rust_str(op)}, &{current}, &{value})",
                            scope)
        elif isinstance(target, ast.Attribute):
            obj = self.new_temp("obj")
            self.emit(f"let {obj} = {self.expr(target.value, scope)};")
            value = self.expr(node.value, scope)
            self.emit(f"py_set_attr(&{obj}, {rust_str(target.attr)}, "
                      f"py_aug_assign({rust_str(op)}, "
                      f"&py_attr(&{obj}, {rust_str(target.attr)}), &{value}));")
        elif isinstance(target, ast.Subscript):
            obj = self.new_temp("obj")
            idx = self.new_temp("idx")
            self.emit(f"let {obj} = {self.expr(target.value, scope)};")
            self.emit(f"let {idx} = {self.subscript_index(target.slice, scope)};")
            value = self.expr(node.value, scope)
            self.emit(f"py_set_item(&{obj}, &{idx}, "
                      f"&py_aug_assign({rust_str(op)}, "
                      f"&py_subscript(&{obj}, &{idx}), &{value}));")
        else:
            raise NotImplementedError("AugAssign target")

    def stmt_If(self, node, scope):
        self.emit(f"if py_truthy(&{self.expr(node.test, scope)}) {{")
        self.indent += 1
        self.stmts(node.body, scope)
        self.indent -= 1
        if node.orelse:
            self.emit("} else {")
            self.indent += 1
            self.stmts(node.orelse, scope)
            self.indent -= 1
        self.emit("}")

    def loop_body_closure(self, body, scope):
        """💡 ループ本体をクロージャ式にする"""
        temps_before = set(self.temps_defined)
        saved_lines, saved_indent = self.lines, self.indent
        saved_ctl = (self._in_direct_func, self._loop_mode,
                     self._loop_broke_var)
        self.lines, self.indent = [], 0
        self._in_direct_func = False
        self._loop_mode = "signal"
        self._loop_broke_var = None
        self.emit("move || {")
        self.indent += 1
        self.stmts(body, scope)
        self.indent -= 1
        self.emit("}")
        code = "\n".join(self.lines)
        self.lines, self.indent = saved_lines, saved_indent
        (self._in_direct_func, self._loop_mode,
         self._loop_broke_var) = saved_ctl
        return self.wrap_captures(code, body, scope, temps_before)

    def stmt_While(self, node, scope):
        broke = self.new_temp("broke")
        if node.orelse:
            self.emit(f"let mut {broke} = false;")
        self.emit(f"while py_truthy(&{self.expr(node.test, scope)}) {{")
        self.indent += 1
        if not loop_crosses_try_with(node.body):
            saved_loop = (self._loop_mode, self._loop_broke_var)
            self._loop_mode = "direct"
            self._loop_broke_var = broke if node.orelse else None
            self.stmts(node.body, scope)
            self._loop_mode, self._loop_broke_var = saved_loop
        else:
            code = self.new_temp("code")
            closure = self.loop_body_closure(node.body, scope)
            self.emit(f"let {code} = py_run_loop_body({closure});")
            if node.orelse:
                self.emit(f"if {code} == 1 {{ {broke} = true; break; }}")
            else:
                self.emit(f"if {code} == 1 {{ break; }}")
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
        self.emit(f"let {it} = py_iterate(&{self.expr(node.iter, scope)});")
        if node.orelse:
            self.emit(f"let mut {broke} = false;")
        self.emit("loop {")
        self.indent += 1
        item = self.new_temp("item")
        self.emit(f"let Some({item}) = py_iter_next(&{it}) else {{ break; }};")
        self.assign(node.target, item, scope)
        if not loop_crosses_try_with(node.body):
            saved_loop = (self._loop_mode, self._loop_broke_var)
            self._loop_mode = "direct"
            self._loop_broke_var = broke if node.orelse else None
            self.stmts(node.body, scope)
            self._loop_mode, self._loop_broke_var = saved_loop
        else:
            code = self.new_temp("code")
            closure = self.loop_body_closure(node.body, scope)
            self.emit(f"let {code} = py_run_loop_body({closure});")
            if node.orelse:
                self.emit(f"if {code} == 1 {{ {broke} = true; break; }}")
            else:
                self.emit(f"if {code} == 1 {{ break; }}")
        self.indent -= 1
        self.emit("}")
        if node.orelse:
            self.emit(f"if !{broke} {{")
            self.indent += 1
            self.stmts(node.orelse, scope)
            self.indent -= 1
            self.emit("}")

    def stmt_Try(self, node, scope):
        # 💡 finally付きは全体をcatch_unwindで包み、全経路で実行する
        if node.finalbody:
            inner = ast.Try(body=node.body, handlers=node.handlers,
                            orelse=node.orelse, finalbody=[])
            temps_before = set(self.temps_defined)
            saved_lines, saved_indent = self.lines, self.indent
            saved_ctl = (self._in_direct_func, self._loop_mode,
                         self._loop_broke_var)
            self.lines, self.indent = [], 0
            self._in_direct_func = False
            self._loop_mode = "signal"
            self._loop_broke_var = None
            self.emit("move || {")
            self.indent += 1
            self.stmt_Try(inner, scope)
            self.indent -= 1
            self.emit("}")
            body_code = "\n".join(self.lines)
            self.lines, self.indent = saved_lines, saved_indent
            (self._in_direct_func, self._loop_mode,
             self._loop_broke_var) = saved_ctl
            body_code = self.wrap_captures(
                body_code, node.body + node.orelse +
                [stmt for h in node.handlers for stmt in h.body],
                scope, temps_before)
            result = self.new_temp("result")
            self.emit(f"let {result} = std::panic::catch_unwind("
                      f"std::panic::AssertUnwindSafe({body_code}));")
            self.stmts(node.finalbody, scope)
            self.emit(f"if let Err(payload) = {result} {{")
            self.indent += 1
            self.emit("std::panic::resume_unwind(payload);")
            self.indent -= 1
            self.emit("}")
            return
        # 💡 try/exceptはcatch_unwindで再現する
        handled = self.new_temp("handled")
        result = self.new_temp("result")
        exc = self.new_temp("exc")
        if node.orelse:
            self.emit(f"let mut {handled} = false;")
        temps_before = set(self.temps_defined)
        saved_lines, saved_indent = self.lines, self.indent
        saved_ctl = (self._in_direct_func, self._loop_mode,
                     self._loop_broke_var)
        self.lines, self.indent = [], 0
        self._in_direct_func = False
        self._loop_mode = "signal"
        self._loop_broke_var = None
        self.emit("move || {")
        self.indent += 1
        self.stmts(node.body, scope)
        self.indent -= 1
        self.emit("}")
        body_code = "\n".join(self.lines)
        self.lines, self.indent = saved_lines, saved_indent
        (self._in_direct_func, self._loop_mode,
         self._loop_broke_var) = saved_ctl
        body_code = self.wrap_captures(body_code, node.body, scope,
                                       temps_before)
        self.emit(f"let {result} = std::panic::catch_unwind("
                  f"std::panic::AssertUnwindSafe({body_code}));")
        self.emit(f"match {result} {{")
        self.indent += 1
        self.emit("Ok(()) => {}")
        self.emit(f"Err({exc}) => {{")
        self.indent += 1
        if node.handlers:
            # 💡 シグナル・Python例外以外はそのまま投げ直す
            self.emit(f"let {exc} = match {exc}.downcast::<Value>() {{")
            self.indent += 1
            self.emit("Ok(boxed) => *boxed,")
            self.emit("Err(payload) => std::panic::resume_unwind(payload),")
            self.indent -= 1
            self.emit("};")
            matched = self.new_temp("matched")
            self.emit(f"let mut {matched} = false;")
            for handler in node.handlers:
                if handler.type is None:
                    cond = f"py_is_exc(&{exc})"
                else:
                    cond = (f"py_exc_matches(&{exc}, "
                            f"&{self.expr(handler.type, scope)})")
                self.emit(f"if !{matched} && {cond} {{")
                self.indent += 1
                self.emit(f"{matched} = true;")
                if node.orelse:
                    self.emit(f"{handled} = true;")
                self.emit(f"py_current_exc_push({exc}.clone());")
                if handler.name:
                    self.store_name(handler.name, exc + ".clone()", scope)
                # 💡 ハンドラ内の例外でも現在例外を戻す
                temps_before = set(self.temps_defined)
                saved_lines, saved_indent = self.lines, self.indent
                saved_ctl = (self._in_direct_func, self._loop_mode,
                             self._loop_broke_var)
                self.lines, self.indent = [], 0
                self._in_direct_func = False
                self._loop_mode = "signal"
                self._loop_broke_var = None
                self.emit("move || {")
                self.indent += 1
                self.stmts(handler.body, scope)
                self.indent -= 1
                self.emit("}")
                handler_code = "\n".join(self.lines)
                self.lines, self.indent = saved_lines, saved_indent
                (self._in_direct_func, self._loop_mode,
                 self._loop_broke_var) = saved_ctl
                handler_code = self.wrap_captures(
                    handler_code, handler.body, scope, temps_before)
                hresult = self.new_temp("hresult")
                self.emit(f"let {hresult} = std::panic::catch_unwind("
                          f"std::panic::AssertUnwindSafe({handler_code}));")
                self.emit("py_current_exc_pop();")
                if handler.name:
                    self.store_name(handler.name, "v_unbound()", scope)
                self.emit(f"if let Err(payload) = {hresult} {{")
                self.indent += 1
                self.emit("std::panic::resume_unwind(payload);")
                self.indent -= 1
                self.emit("}")
                self.indent -= 1
                self.emit("}")
            self.emit(f"if !{matched} {{")
            self.indent += 1
            self.emit(f"py_raise_value({exc});")
            self.indent -= 1
            self.emit("}")
        else:
            self.emit(f"std::panic::resume_unwind({exc});")
        self.indent -= 1
        self.emit("}")
        self.indent -= 1
        self.emit("}")
        if node.orelse:
            self.emit(f"if !{handled} {{")
            self.indent += 1
            self.stmts(node.orelse, scope)
            self.indent -= 1
            self.emit("}")

    def stmt_With(self, node, scope):
        if len(node.items) > 1:
            first = ast.With(items=node.items[:1], body=[
                ast.With(items=node.items[1:], body=node.body)])
            self.stmt_With(first, scope)
            return
        item = node.items[0]
        mgr = self.new_temp("mgr")
        self.emit(f"let {mgr} = {self.expr(item.context_expr, scope)};")
        entered = self.new_temp("entered")
        self.emit(f"let {entered} = py_with_enter(&{mgr});")
        if item.optional_vars is not None:
            self.assign(item.optional_vars, entered, scope)
        result = self.new_temp("result")
        closure = self.loop_body_closure(node.body, scope)
        self.emit(f"let {result} = std::panic::catch_unwind("
                  f"std::panic::AssertUnwindSafe({closure}));")
        self.emit(f"match {result} {{")
        self.indent += 1
        self.emit(f"Ok(()) => {{ py_with_exit(&{mgr}, None); }}")
        payload = self.new_temp("payload")
        self.emit(f"Err({payload}) => {{")
        self.indent += 1
        self.emit(f"match {payload}.downcast::<Value>() {{")
        self.indent += 1
        self.emit("Ok(boxed) => {")
        self.indent += 1
        self.emit(f"if !py_with_exit(&{mgr}, Some(&*boxed)) {{")
        self.indent += 1
        self.emit("py_raise_value(*boxed);")
        self.indent -= 1
        self.emit("}")
        self.indent -= 1
        self.emit("}")
        self.emit("Err(payload) => {")
        self.indent += 1
        self.emit(f"py_with_exit(&{mgr}, None);")
        self.emit("std::panic::resume_unwind(payload);")
        self.indent -= 1
        self.emit("}")
        self.indent -= 1
        self.emit("}")
        self.indent -= 1
        self.emit("}")
        self.indent -= 1
        self.emit("}")

    def stmt_Raise(self, node, scope):
        if node.exc is None:
            self.emit("py_reraise();")
        else:
            self.emit(f"py_raise_obj(&{self.expr(node.exc, scope)});")

    def stmt_Assert(self, node, scope):
        msg = self.expr(node.msg, scope) if node.msg else "v_none()"
        self.emit(f"py_assert(py_truthy(&{self.expr(node.test, scope)}), &{msg});")

    def stmt_Delete(self, node, scope):
        for target in node.targets:
            if isinstance(target, ast.Subscript):
                obj = self.expr(target.value, scope)
                idx = self.subscript_index(target.slice, scope)
                self.emit(f"py_del_item(&{obj}, &{idx});")
            elif isinstance(target, ast.Attribute):
                obj = self.expr(target.value, scope)
                self.emit(f"py_del_attr(&{obj}, {rust_str(target.attr)});")
            elif isinstance(target, ast.Name):
                self.store_name(target.id, "v_unbound()", scope)

    def stmt_Import(self, node, scope):
        for alias in node.names:
            top = alias.name.split(".")[0]
            if alias.asname:
                value = f"py_module_of({rust_str(alias.name)})"
                self.store_name(alias.asname, value, scope)
            else:
                value = f"py_module_of({rust_str(top)})"
                self.store_name(top, value, scope)

    def stmt_ImportFrom(self, node, scope):
        if node.level > 0:
            mod = node.module
            for alias in node.names:
                if mod is None:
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
                if node.module in ("collections.abc", "typing",
                                   "dataclasses", "enum"):
                    value = "v_none()"
                else:
                    value = (f"py_attr(&py_module_of({rust_str(node.module)}), "
                             f"{rust_str(alias.name)})")
                self.store_name(alias.asname or alias.name, value, scope)

    def cross_module(self, mod, name):
        prefix = "init" if mod == "__init__" else mod
        if name is None:
            return f"py_module_of({rust_str('asl.' + mod)})"
        return (f"py_load_global(&g_get({rust_str(prefix + '.' + name)}), "
                f"{rust_str(name)})")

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
            self.emit(f"py_set_attr(&{obj}, {rust_str(target.attr)}, {value});")
        elif isinstance(target, ast.Subscript):
            obj = self.expr(target.value, scope)
            idx = self.subscript_index(target.slice, scope)
            self.emit(f"py_set_item(&{obj}, &{idx}, &{value});")
        elif isinstance(target, (ast.Tuple, ast.List)):
            starred = [i for i, e in enumerate(target.elts)
                       if isinstance(e, ast.Starred)]
            tmp = self.new_temp("unpack")
            if starred:
                idx = starred[0]
                before = idx
                after = len(target.elts) - idx - 1
                self.emit(f"let {tmp} = py_unpack_star(&{value}, {before}, {after});")
                for i, elt in enumerate(target.elts):
                    self.assign(elt.value if isinstance(elt, ast.Starred)
                                else elt, f"{tmp}[{i}].clone()", scope)
            else:
                self.emit(f"let {tmp} = py_unpack(&{value}, {len(target.elts)});")
                for i, elt in enumerate(target.elts):
                    self.assign(elt, f"{tmp}[{i}].clone()", scope)
        elif isinstance(target, ast.Starred):
            self.assign(target.value, value, scope)
        else:
            raise NotImplementedError(f"assign {type(target).__name__}")

    def store_name(self, name, value, scope):
        kind, found = scope.lookup(name)
        if kind == "local":
            self.emit(f"cell_store(&v_{name}, {value});")
        elif kind == "class":
            self.emit(f"{found.class_vars_name}.borrow_mut().insert("
                      f"{rust_str(name)}.to_string(), {value});")
        else:
            if name not in self.module_scope.locals:
                self.module_scope.locals.add(name)
            self.emit(f"g_set({rust_str(self.global_key(name))}, {value});")

    def load_name(self, name, scope):
        if name == "__name__":
            mod_name = "asl" if self.module == "__init__" \
                else "asl." + self.module
            return f"v_str({rust_str(mod_name)})"
        kind, found = scope.lookup(name)
        if kind == "local":
            return f"cell_load(&v_{name}, {rust_str(name)})"
        if kind == "class":
            return (f"{found.class_vars_name}.borrow().get({rust_str(name)})"
                    f".cloned().unwrap_or_else(v_none)")
        if kind == "global":
            return (f"py_load_global(&g_get({rust_str(self.global_key(name))}), "
                    f"{rust_str(name)})")
        return f"py_builtin({rust_str(name)})"

    # 📌 関数
    def function_body_code(self, node, scope, bind_params, self_param,
                           kind):
        """💡 関数本体のRustコードを生成する"""
        args = node.args
        kwonly = [a.arg for a in args.kwonlyargs]
        defaults = [self.expr(d, scope) for d in args.defaults]
        kw_defaults = [
            self.expr(d, scope) if d is not None else "v_no_default()"
            for d in args.kw_defaults
        ]
        fn_scope = Scope("function", scope)
        all_params = bind_params + kwonly
        if self_param:
            all_params = [self_param] + all_params
        fn_scope.locals = collect_locals(node.body, all_params)
        fn_scope.params = set(all_params)
        fn_scope.class_name = getattr(scope, "pending_class_name", None)
        fn_scope.self_name = self_param
        saved_lines, saved_indent = self.lines, self.indent
        self.lines, self.indent = [], 0
        bound = self.new_temp("bound")
        params_list = ", ".join(rust_str(p) for p in bind_params)
        kwonly_list = ", ".join(rust_str(p) for p in kwonly)
        self.emit(f"let {bound} = py_bind({rust_str(node.name)}, "
                  f"&[{params_list}], vec![{', '.join(defaults)}], "
                  f"&[{kwonly_list}], vec![{', '.join(kw_defaults)}], "
                  f"args, kwargs);")
        for i, p in enumerate(bind_params + kwonly):
            self.emit(f"let v_{p} = cell({bound}[{i}].clone());")
        if self_param:
            self.emit(f"let v_{self_param} = cell(self_value.clone());")
        for name in sorted(fn_scope.locals - fn_scope.params):
            self.emit(f"let v_{name} = cell(v_unbound());")
        saved_ctl = (self._in_direct_func, self._loop_mode,
                     self._loop_broke_var)
        if not func_needs_signal(node.body):
            self.emit("let _py_depth = PyDepthGuard::enter();")
            self._in_direct_func = True
            self._loop_mode = "signal"
            self._loop_broke_var = None
            self.stmts(node.body, fn_scope)
            if not node.body or not isinstance(
                node.body[-1], (ast.Return, ast.Raise)
            ):
                self.emit("v_none()")
        else:
            temps_before = set(self.temps_defined)
            saved2_lines, saved2_indent = self.lines, self.indent
            self.lines, self.indent = [], 0
            self._in_direct_func = False
            self._loop_mode = "signal"
            self._loop_broke_var = None
            self.emit("move || {")
            self.indent += 1
            self.stmts(node.body, fn_scope)
            self.indent -= 1
            self.emit("}")
            body_closure = "\n".join(self.lines)
            self.lines, self.indent = saved2_lines, saved2_indent
            # 💡 本体クロージャはローカルセルをすべて捕捉する
            captures = [f"v_{name}" for name in sorted(fn_scope.locals)]
            for name in sorted(set(re.findall(r"\bt\d+_[a-z_]+\b",
                                              body_closure))):
                if name in temps_before and name not in captures:
                    captures.append(name)
            # 💡 外側スコープのセルも捕捉する
            for name in self.free_cells(node.body, scope):
                if name not in captures and \
                        name[2:] not in fn_scope.locals:
                    captures.append(name)
            clones = " ".join(f"let {name} = {name}.clone();"
                              for name in captures)
            self.emit(f"py_run_func({{ {clones} {body_closure} }})")
        (self._in_direct_func, self._loop_mode,
         self._loop_broke_var) = saved_ctl
        code = "\n".join(self.lines)
        self.lines, self.indent = saved_lines, saved_indent
        return code

    def function_value(self, node, scope):
        args = node.args
        params = [a.arg for a in args.posonlyargs + args.args]
        temps_before = set(self.temps_defined)
        body = self.function_body_code(node, scope, params, None, "instance")
        closure = (f"py_func({rust_str(node.name)}, "
                   f"move |args: &[Value], kwargs: &Kwargs| -> Value {{\n"
                   f"{body}\n}})")
        return self.wrap_captures(closure, [node], scope, temps_before)

    def method_value(self, node, scope, kind, class_name):
        args = node.args
        params = [a.arg for a in args.posonlyargs + args.args]
        if kind == "static":
            bind_params = params
            self_param = None
        else:
            bind_params = params[1:]
            self_param = params[0]
        scope.pending_class_name = class_name if kind != "static" else None
        temps_before = set(self.temps_defined)
        body = self.function_body_code(node, scope, bind_params,
                                       self_param, kind)
        scope.pending_class_name = None
        closure = (f"py_method({rust_str(kind)}, "
                   f"move |self_value: Value, args: &[Value], "
                   f"kwargs: &Kwargs| -> Value {{\n{body}\n}})")
        return self.wrap_captures(closure, [node], scope, temps_before)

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
        class_scope.class_vars_name = self.new_temp("class_vars")
        methods = []
        fields = []
        defaults = []
        enum_members = []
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
                    f"({rust_str(stmt.name)}, " +
                    self.method_value(stmt, class_scope, kind, node.name) +
                    ")")
            elif isinstance(stmt, ast.AnnAssign) and \
                    isinstance(stmt.target, ast.Name):
                fields.append(stmt.target.id)
                if stmt.value is not None:
                    defaults.append(
                        f"({rust_str(stmt.target.id)}, " +
                        self.expr(stmt.value, class_scope) + ")")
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
        self.emit(f"let {class_scope.class_vars_name}: "
                  f"std::rc::Rc<std::cell::RefCell<"
                  f"std::collections::HashMap<String, Value>>> = "
                  f"std::rc::Rc::new(std::cell::RefCell::new("
                  f"std::collections::HashMap::new()));")
        self.emit(f"let {tmp} = py_make_class({rust_str(node.name)}, "
                  f"vec![{', '.join(bases)}], "
                  f"vec![{', '.join(methods)}], "
                  f"{class_scope.class_vars_name}.clone());")
        for line in class_body:
            self.emit(line)
        if is_dataclass:
            self.emit(
                f"py_make_dataclass(&{tmp}, "
                f"&[{', '.join(rust_str(f) for f in fields)}], "
                f"vec![{', '.join(defaults)}], "
                f"{'true' if frozen else 'false'});")
        if is_enum:
            self.emit(
                f"py_make_enum(&{tmp}, "
                f"&[{', '.join(rust_str(m) for m in enum_members)}]);")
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
            return "v_none()"
        if v is True:
            return "v_bool(true)"
        if v is False:
            return "v_bool(false)"
        if isinstance(v, str):
            return f"v_str({rust_str(v)})"
        if isinstance(v, bytes):
            items = ", ".join(str(b) for b in v)
            return f"v_bytes(vec![{items}])"
        if isinstance(v, int):
            if -(2**62) < v < 2**62:
                return f"v_int({v})"
            return f"v_int_str({rust_str(str(v))})"
        if isinstance(v, float):
            if v != v:
                return "v_float(f64::NAN)"
            if v == float("inf"):
                return "v_float(f64::INFINITY)"
            if v == float("-inf"):
                return "v_float(f64::NEG_INFINITY)"
            return f"v_float({v!r})"
        if v is Ellipsis:
            return "Value::Ellipsis"
        raise NotImplementedError(f"constant {v!r}")

    def expr_Name(self, node, scope):
        return self.load_name(node.id, scope)

    def expr_Attribute(self, node, scope):
        return (f"py_attr(&{self.expr(node.value, scope)}, "
                f"{rust_str(node.attr)})")

    def subscript_index(self, node, scope):
        if isinstance(node, ast.Slice):
            lower = self.expr(node.lower, scope) if node.lower else "v_none()"
            upper = self.expr(node.upper, scope) if node.upper else "v_none()"
            step = self.expr(node.step, scope) if node.step else "v_none()"
            return (f"Value::Slice(std::rc::Rc::new(SliceData "
                    f"{{ start: {lower}, stop: {upper}, step: {step} }}))")
        return self.expr(node, scope)

    def expr_Subscript(self, node, scope):
        return (f"py_subscript(&{self.expr(node.value, scope)}, "
                f"&{self.subscript_index(node.slice, scope)})")

    def expr_Call(self, node, scope):
        if isinstance(node.func, ast.Name) and node.func.id == "super" \
                and not node.args:
            kind, _ = scope.lookup("super")
            if kind == "builtin" and scope.class_name:
                return (f"py_super_of(&{self.load_name(scope.class_name, scope)}, "
                        f"&cell_load(&v_{scope.self_name}, "
                        f"{rust_str(scope.self_name)}))")
        if any(isinstance(a, ast.Starred) for a in node.args):
            parts = []
            for a in node.args:
                if isinstance(a, ast.Starred):
                    parts.append(f"ArgPart::Star({self.expr(a.value, scope)})")
                else:
                    parts.append(f"ArgPart::Arg({self.expr(a, scope)})")
            args = f"&py_arg_list(vec![{', '.join(parts)}])"
        elif node.args:
            args = ("&[" +
                    ", ".join(self.expr(a, scope) for a in node.args) + "]")
        else:
            args = "&[]"
        if isinstance(node.func, ast.Attribute):
            obj = self.expr(node.func.value, scope)
            name = rust_str(node.func.attr)
            if node.keywords:
                pairs = []
                for kw in node.keywords:
                    if kw.arg is None:
                        pairs.append(f"(None, {self.expr(kw.value, scope)})")
                    else:
                        pairs.append(f"(Some({rust_str(kw.arg)}), "
                                     f"{self.expr(kw.value, scope)})")
                kwargs = f"py_kwargs(vec![{', '.join(pairs)}])"
                return f"py_call_method(&{obj}, {name}, {args}, &{kwargs})"
            return f"py_call_method_no_kw(&{obj}, {name}, {args})"
        fn = self.expr(node.func, scope)
        if node.keywords:
            pairs = []
            for kw in node.keywords:
                if kw.arg is None:
                    pairs.append(f"(None, {self.expr(kw.value, scope)})")
                else:
                    pairs.append(f"(Some({rust_str(kw.arg)}), "
                                 f"{self.expr(kw.value, scope)})")
            kwargs = f"py_kwargs(vec![{', '.join(pairs)}])"
            return f"py_call(&{fn}, {args}, &{kwargs})"
        return f"py_call_no_kw(&{fn}, {args})"

    def expr_BinOp(self, node, scope):
        op = BINOPS[type(node.op)]
        return (f"py_bin_op({rust_str(op)}, &{self.expr(node.left, scope)}, "
                f"&{self.expr(node.right, scope)})")

    def expr_UnaryOp(self, node, scope):
        if isinstance(node.op, ast.Not):
            return f"v_bool(!py_truthy(&{self.expr(node.operand, scope)}))"
        op = {ast.USub: "-", ast.UAdd: "+", ast.Invert: "~"}[type(node.op)]
        return f"py_unary({rust_str(op)}, &{self.expr(node.operand, scope)})"

    def expr_BoolOp(self, node, scope):
        values = node.values
        temps_before = set(self.temps_defined)
        result = self.expr(values[-1], scope)
        result_node = values[-1]
        for value in reversed(values[:-1]):
            helper = "py_and" if isinstance(node.op, ast.And) else "py_or"
            if result == "v_none()":
                closure = "v_none"
            else:
                closure = self.wrap_captures(
                    f"move || {result}", [result_node], scope, temps_before
                )
            temps_before = set(self.temps_defined)
            result = (f"{helper}(&{self.expr(value, scope)}, {closure})")
            result_node = value
        return result

    def expr_IfExp(self, node, scope):
        temps_before = set(self.temps_defined)
        body_code = self.expr(node.body, scope)
        body_closure = (
            "v_none"
            if body_code == "v_none()"
            else self.wrap_captures(
                f"move || {body_code}", [node.body], scope, temps_before
            )
        )
        temps_before = set(self.temps_defined)
        else_code = self.expr(node.orelse, scope)
        else_closure = (
            "v_none"
            if else_code == "v_none()"
            else self.wrap_captures(
                f"move || {else_code}", [node.orelse], scope, temps_before
            )
        )
        return (f"py_cond(py_truthy(&{self.expr(node.test, scope)}), "
                f"{body_closure}, {else_closure})")

    def compare_one(self, op, left, right):
        name = CMPOPS[type(op)]
        if name == "==":
            return f"py_eq(&{left}, &{right})"
        if name == "!=":
            return f"!py_eq(&{left}, &{right})"
        if name == "in":
            return f"py_contains(&{right}, &{left})"
        if name == "not in":
            return f"!py_contains(&{right}, &{left})"
        if name == "is":
            return f"py_is(&{left}, &{right})"
        if name == "is not":
            return f"!py_is(&{left}, &{right})"
        return f"py_compare_op({rust_str(name)}, &{left}, &{right})"

    def expr_Compare(self, node, scope):
        if len(node.ops) == 1:
            return ("v_bool(" + self.compare_one(
                node.ops[0], self.expr(node.left, scope),
                self.expr(node.comparators[0], scope)) + ")")
        saved_lines, saved_indent = self.lines, self.indent
        self.lines, self.indent = [], 0
        self.emit("{")
        self.indent += 1
        prev = self.new_temp("cmp")
        self.emit(f"let {prev} = {self.expr(node.left, scope)};")
        result = self.new_temp("cmp_result")
        self.emit(f"let mut {result} = true;")
        for op, comparator in zip(node.ops, node.comparators, strict=True):
            cur = self.new_temp("cmp")
            self.emit(f"let {cur} = if {result} {{ "
                      f"{self.expr(comparator, scope)} }} else {{ v_none() }};")
            self.emit(f"if {result} && !{self.compare_one(op, prev, cur)} "
                      f"{{ {result} = false; }}")
            prev = cur
        self.emit(f"v_bool({result})")
        self.indent -= 1
        self.emit("}")
        body = "\n".join(self.lines)
        self.lines, self.indent = saved_lines, saved_indent
        return body

    def expr_List(self, node, scope):
        if any(isinstance(e, ast.Starred) for e in node.elts):
            parts = []
            for e in node.elts:
                if isinstance(e, ast.Starred):
                    parts.append(f"ArgPart::Star({self.expr(e.value, scope)})")
                else:
                    parts.append(f"ArgPart::Arg({self.expr(e, scope)})")
            return f"v_list(py_arg_list(vec![{', '.join(parts)}]))"
        items = ", ".join(self.expr(e, scope) for e in node.elts)
        return f"v_list(vec![{items}])"

    def expr_Tuple(self, node, scope):
        if any(isinstance(e, ast.Starred) for e in node.elts):
            parts = []
            for e in node.elts:
                if isinstance(e, ast.Starred):
                    parts.append(f"ArgPart::Star({self.expr(e.value, scope)})")
                else:
                    parts.append(f"ArgPart::Arg({self.expr(e, scope)})")
            return f"v_tuple(py_arg_list(vec![{', '.join(parts)}]))"
        items = ", ".join(self.expr(e, scope) for e in node.elts)
        return f"v_tuple(vec![{items}])"

    def expr_Set(self, node, scope):
        items = ", ".join(self.expr(e, scope) for e in node.elts)
        return f"py_set_literal(vec![{items}])"

    def expr_Dict(self, node, scope):
        pairs = []
        for key, value in zip(node.keys, node.values, strict=True):
            if key is None:
                pairs.append(f"(None, {self.expr(value, scope)})")
            else:
                pairs.append(f"(Some({self.expr(key, scope)}), "
                             f"{self.expr(value, scope)})")
        return f"py_dict_literal(vec![{', '.join(pairs)}])"

    def expr_Starred(self, node, scope):
        return self.expr(node.value, scope)

    def expr_JoinedStr(self, node, scope):
        parts = []
        for value in node.values:
            if isinstance(value, ast.Constant):
                if value.value:
                    parts.append(rust_str(value.value))
            else:
                parts.append(f"&{self.expr(value, scope)}")
        if not parts:
            return 'v_str("")'
        if len(parts) == 1:
            return f"v_string(py_fstr(&[{parts[0]}]))"
        return f"v_string(py_fstr(&[{', '.join(parts)}]))"

    def expr_FormattedValue(self, node, scope):
        conversion = {115: "s", 114: "r", 97: "a"}.get(
            node.conversion, "")
        conv = ord(conversion) if conversion else 0
        if node.format_spec is not None:
            spec_expr = self.expr(node.format_spec, scope)
            return (f"py_fstr_value(&{self.expr(node.value, scope)}, "
                    f"{conv}, &py_str(&{spec_expr}))")
        return (f"py_fstr_value(&{self.expr(node.value, scope)}, "
                f"{conv}, \"\")")

    def expr_Lambda(self, node, scope):
        fake = ast.FunctionDef(
            name="<lambda>", args=node.args,
            body=[ast.Return(value=node.body)],
            decorator_list=[], returns=None)
        return self.function_value(fake, scope)

    def expr_NamedExpr(self, node, scope):
        value = self.expr(node.value, scope)
        tmp = self.new_temp("walrus")
        saved_lines, saved_indent = self.lines, self.indent
        self.lines, self.indent = [], 0
        self.emit("{")
        self.indent += 1
        self.emit(f"let {tmp} = {value};")
        self.assign(node.target, tmp + ".clone()", scope)
        self.emit(tmp)
        self.indent -= 1
        self.emit("}")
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
        temps_before = set(self.temps_defined)
        saved_lines, saved_indent = self.lines, self.indent
        self.lines, self.indent = [], 0
        self.emit("{")
        self.indent += 1
        for name in sorted(comp_scope.locals):
            self.emit(f"let v_{name} = cell(v_unbound());")
        if kind == "dict":
            self.emit("let result = v_dict();")
        else:
            self.emit("let mut items: Vec<Value> = Vec::new();")
        self.comp_loops(node, scope, comp_scope, 0, kind)
        if kind == "dict":
            self.emit("result")
        elif kind == "set":
            self.emit("py_to_set(&items)")
        else:
            self.emit("v_list(items)")
        self.indent -= 1
        self.emit("}")
        body = "\n".join(self.lines)
        self.lines, self.indent = saved_lines, saved_indent
        # 💡 外側セルの捕捉はブロック先頭で複製する
        captures = [name for name in self.free_cells([node], scope)
                    if name[2:] not in comp_scope.locals]
        for name in sorted(set(re.findall(r"\bt\d+_[a-z_]+\b", body))):
            # 💡 クロージャ内部で定義される一時変数は捕捉しない
            if f"let {name}" in body or f"let mut {name}" in body:
                continue
            if name in temps_before and name not in captures:
                captures.append(name)
        if captures:
            clones = " ".join(f"let {name} = {name}.clone();"
                              for name in captures)
            body = "{ " + clones + " " + body + " }"
        return body

    def comp_loops(self, node, scope, comp_scope, index, kind):
        if index >= len(node.generators):
            if kind == "dict":
                self.emit(
                    f"py_dict_set(&result, "
                    f"&{self.expr(node.key, comp_scope)}, "
                    f"&{self.expr(node.value, comp_scope)});")
            else:
                self.emit(
                    f"items.push({self.expr(node.elt, comp_scope)});")
            return
        gen = node.generators[index]
        iter_scope = scope if index == 0 else comp_scope
        it = self.new_temp("iter")
        self.emit(f"let {it} = py_iterate(&{self.expr(gen.iter, iter_scope)});")
        self.emit("loop {")
        self.indent += 1
        item = self.new_temp("item")
        self.emit(f"let Some({item}) = py_iter_next(&{it}) else {{ break; }};")
        self.assign(gen.target, item, comp_scope)
        for cond in gen.ifs:
            self.emit(f"if py_truthy(&{self.expr(cond, comp_scope)}) {{")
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
        temps_before = set(self.temps_defined)
        saved_lines, saved_indent = self.lines, self.indent
        self.lines, self.indent = [], 0
        self.emit("{")
        self.indent += 1
        for name in sorted(comp_scope.locals):
            self.emit(f"let v_{name} = cell(v_unbound());")
        levels = len(node.generators)
        for i in range(levels):
            self.emit(f"let it{i}: std::rc::Rc<std::cell::RefCell<"
                      f"Option<Value>>> = std::rc::Rc::new("
                      f"std::cell::RefCell::new(None));")
            self.emit(f"let inner_active{i}: std::rc::Rc<std::cell::Cell<bool>>"
                      f" = std::rc::Rc::new(std::cell::Cell::new(false));")
        self.emit(f"*it0.borrow_mut() = Some(py_iterate("
                  f"&{self.expr(node.generators[0].iter, scope)}));")
        self.emit("let done = std::rc::Rc::new(std::cell::Cell::new(false));")
        # 💡 pullは再帰するためRc<dyn Fn>で自己参照する
        self.emit("let pull: std::rc::Rc<std::cell::RefCell<Option<"
                  "std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = "
                  "std::rc::Rc::new(std::cell::RefCell::new(None));")
        pull_clone = self.new_temp("pull")
        self.emit(f"let {pull_clone} = pull.clone();")
        # 💡 本体クロージャが捕捉するセル一覧
        capture_names = [f"v_{name}" for name in sorted(comp_scope.locals)]
        capture_names += [f"it{i}" for i in range(levels)]
        capture_names += [f"inner_active{i}" for i in range(levels)]
        capture_names.append(pull_clone)
        for name in self.free_cells([node], scope):
            if name not in capture_names and \
                    name[2:] not in comp_scope.locals:
                capture_names.append(name)
        clones = " ".join(f"let {name} = {name}.clone();"
                          for name in capture_names)
        self.emit(f"*pull.borrow_mut() = Some(std::rc::Rc::new({{ {clones} "
                  f"move |level: usize| -> Option<Value> {{")
        self.indent += 1
        self.emit("match level {")
        for level in range(levels):
            gen = node.generators[level]
            self.emit(f"{level} => {{")
            self.indent += 1
            self.emit("loop {")
            self.indent += 1
            if level < levels - 1:
                self.emit(f"if inner_active{level}.get() {{")
                self.indent += 1
                value = self.new_temp("value")
                self.emit(f"let {value} = {pull_clone}.borrow().as_ref()"
                          f".unwrap().clone()({level + 1});")
                self.emit(f"if {value}.is_some() {{ return {value}; }}")
                self.emit(f"inner_active{level}.set(false);")
                self.indent -= 1
                self.emit("}")
            if level > 0:
                self.emit(f"if it{level}.borrow().is_none() {{")
                self.indent += 1
                self.emit(f"*it{level}.borrow_mut() = Some(py_iterate("
                          f"&{self.expr(gen.iter, comp_scope)}));")
                self.indent -= 1
                self.emit("}")
            item = self.new_temp("item")
            self.emit(f"let {item} = {{ let iter_value = "
                      f"it{level}.borrow().clone().unwrap(); "
                      f"py_iter_next(&iter_value) }};")
            self.emit(f"let Some({item}) = {item} else {{")
            self.indent += 1
            self.emit(f"*it{level}.borrow_mut() = None;")
            self.emit("return None;")
            self.indent -= 1
            self.emit("};")
            self.assign(gen.target, item, comp_scope)
            conds = " && ".join(
                f"py_truthy(&{self.expr(c, comp_scope)})" for c in gen.ifs)
            if conds:
                self.emit(f"if !({conds}) {{ continue; }}")
            if level == levels - 1:
                self.emit(f"return Some({self.expr(node.elt, comp_scope)});")
            else:
                self.emit(f"inner_active{level}.set(true);")
                value = self.new_temp("value")
                self.emit(f"let {value} = {pull_clone}.borrow().as_ref()"
                          f".unwrap().clone()({level + 1});")
                self.emit(f"if {value}.is_some() {{ return {value}; }}")
                self.emit(f"inner_active{level}.set(false);")
            self.indent -= 1
            self.emit("}")
            self.indent -= 1
            self.emit("}")
        self.emit("_ => None,")
        self.emit("}")
        self.indent -= 1
        self.emit("} }));")
        self.emit("let pull_for_iter = pull.borrow().as_ref().unwrap().clone();")
        self.emit("Value::Iter(std::rc::Rc::new(std::cell::RefCell::new("
                  "move || {")
        self.indent += 1
        self.emit("if done.get() { return None; }")
        self.emit("let value = pull_for_iter(0);")
        self.emit("if value.is_none() { done.set(true); }")
        self.emit("value")
        self.indent -= 1
        self.emit("})))")
        self.indent -= 1
        self.emit("}")
        body = "\n".join(self.lines)
        self.lines, self.indent = saved_lines, saved_indent
        captures = [name for name in self.free_cells([node], scope)
                    if name[2:] not in comp_scope.locals]
        for name in sorted(set(re.findall(r"\bt\d+_[a-z_]+\b", body))):
            # 💡 クロージャ内部で定義される一時変数は捕捉しない
            if f"let {name}" in body or f"let mut {name}" in body:
                continue
            if name in temps_before and name not in captures:
                captures.append(name)
        if captures:
            clones = " ".join(f"let {name} = {name}.clone();"
                              for name in captures)
            body = "{ " + clones + " " + body + " }"
        return body


INIT_NAMES = set()


def main():
    init_tree = ast.parse((SRC / "__init__.py").read_text(
        encoding="utf-8"))
    INIT_NAMES.update(collect_locals(init_tree.body))
    OUT.mkdir(parents=True, exist_ok=True)
    for module in MODULES:
        path = SRC / (module + ".py")
        tree = ast.parse(path.read_text(encoding="utf-8"))
        gen = Generator(module, tree)
        out_name = "gen_" + ("init" if module == "__init__" else module) \
            + ".rs"
        (OUT / out_name).write_text(gen.generate(), encoding="utf-8")
        print("generated", out_name)
    return 0


if __name__ == "__main__":
    sys.exit(main())
