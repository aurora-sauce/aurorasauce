#!/usr/bin/env python3
"""📌 examples全件でPython版とasl-goの出力を比べる検証

使い方:
  python3 runtimes/go/check_examples.py [--go /path/to/asl-go]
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
    parser.add_argument("--go", default=str(ROOT / "asl-go"))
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
                tempfile.TemporaryDirectory() as go_dir:
            py_result, py_files = run_one(
                [sys.executable, "-m", "asl.cli"], example,
                pathlib.Path(py_dir))
            go_result, go_files = run_one(
                [args.go], example, pathlib.Path(go_dir))
        if py_result == go_result and py_files == go_files:
            matched.append(example.name)
        else:
            mismatched.append(example.name)
            print(f"=== {example.name}")
            if py_result[0] != go_result[0]:
                print(f"  exit: python={py_result[0]} go={go_result[0]}")
            if py_result[1] != go_result[1]:
                py_lines = py_result[1].splitlines()
                go_lines = go_result[1].splitlines()
                for i in range(max(len(py_lines), len(go_lines))):
                    p = py_lines[i] if i < len(py_lines) else "<なし>"
                    g = go_lines[i] if i < len(go_lines) else "<なし>"
                    if p != g:
                        print(f"  stdout[{i}] python: {p[:160]}")
                        print(f"  stdout[{i}] go    : {g[:160]}")
                        break
            if py_result[2] != go_result[2]:
                print(f"  stderr python: {py_result[2][:200]!r}")
                print(f"  stderr go    : {go_result[2][:200]!r}")
            if py_files != go_files:
                print(f"  files python: {sorted(py_files)}")
                print(f"  files go    : {sorted(go_files)}")
                for name in sorted(set(py_files) & set(go_files)):
                    if py_files[name] != go_files[name]:
                        print(f"  file {name} differs")
    print(f"\n一致 {len(matched)} / {len(examples)}")
    if mismatched:
        print("不一致:", ", ".join(mismatched))
    return 0 if not mismatched else 1


if __name__ == "__main__":
    sys.exit(main())
