#!/usr/bin/env python3
"""📌 examples全件でPython版とasl-rustの出力を比べる検証

使い方:
  python3 runtimes/rust/check_examples.py [--rust /path/to/asl-rust]
                                        [--only name,...]
各exampleを別々の一時フォルダで実行し、標準出力・標準誤差・
終了コード・生成ファイルを比べる。入力は同じものを流す。
現在日時・乱数などで一致しないものは不一致として報告する
（理由の分類は目視で行う）。
"""

import argparse
import os
import pathlib
import shutil
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parents[2]

# 💡 askへ流す入力（多めに用意する）
STDIN = "\n".join([
    "卵", "3", "yes", "はい", "100", "トマト", "2.5", "abc",
    "2026-12-23", "quit", "終了", "5", "10", "牛乳", "1",
] * 20) + "\n"


def run_one(command, example, workdir):
    """💡 1件実行して結果を返す"""
    # 💡 exampleとimport先を作業フォルダへ写す
    for src in (ROOT / "examples").glob("*.asl"):
        shutil.copy(src, workdir / src.name)
    env = dict(os.environ)
    env["PYTHONPATH"] = str(ROOT / "src")
    env["TZ"] = "Asia/Tokyo"
    env["COLUMNS"] = "80"
    try:
        proc = subprocess.run(
            command + ["run", example.name],
            input=STDIN, capture_output=True, text=True,
            cwd=workdir, env=env, timeout=30,
        )
        result = (proc.returncode, proc.stdout, proc.stderr)
    except subprocess.TimeoutExpired as e:
        result = ("timeout", e.stdout or "", e.stderr or "")
    # 💡 生成ファイル（example自体は除く）
    files = {}
    for path in sorted(workdir.rglob("*")):
        if path.is_file() and path.suffix != ".asl":
            try:
                files[str(path.relative_to(workdir))] = \
                    path.read_bytes()
            except OSError:
                pass
    return result, files


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--rust", default=str(ROOT / "asl-rust"))
    parser.add_argument("--only", default="")
    args = parser.parse_args()
    examples = sorted((ROOT / "examples").glob("*.asl"))
    if args.only:
        wanted = set(args.only.split(","))
        examples = [e for e in examples if e.stem in wanted]
    matched = []
    mismatched = []
    for example in examples:
        with tempfile.TemporaryDirectory() as py_dir, \
                tempfile.TemporaryDirectory() as rust_dir:
            py_result, py_files = run_one(
                [sys.executable, "-m", "asl.cli"], example,
                pathlib.Path(py_dir))
            rust_result, rust_files = run_one(
                [args.rust], example, pathlib.Path(rust_dir))
        if py_result == rust_result and py_files == rust_files:
            matched.append(example.name)
        else:
            mismatched.append(example.name)
            print(f"=== {example.name}")
            if py_result[0] != rust_result[0]:
                print(f"  exit: python={py_result[0]} rust={rust_result[0]}")
            if py_result[1] != rust_result[1]:
                py_lines = py_result[1].splitlines()
                rust_lines = rust_result[1].splitlines()
                for i in range(max(len(py_lines), len(rust_lines))):
                    p = py_lines[i] if i < len(py_lines) else "<なし>"
                    g = rust_lines[i] if i < len(rust_lines) else "<なし>"
                    if p != g:
                        print(f"  stdout[{i}] python: {p[:160]}")
                        print(f"  stdout[{i}] rust  : {g[:160]}")
                        break
            if py_result[2] != rust_result[2]:
                print(f"  stderr python: {py_result[2][:200]!r}")
                print(f"  stderr rust    : {rust_result[2][:200]!r}")
            if py_files != rust_files:
                print(f"  files python: {sorted(py_files)}")
                print(f"  files rust  : {sorted(rust_files)}")
                for name in sorted(set(py_files) & set(rust_files)):
                    if py_files[name] != rust_files[name]:
                        print(f"  file {name} differs")
    print(f"\n一致 {len(matched)} / {len(examples)}")
    if mismatched:
        print("不一致:", ", ".join(mismatched))
    return 0 if not mismatched else 1


if __name__ == "__main__":
    sys.exit(main())
