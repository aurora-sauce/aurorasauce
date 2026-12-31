#!/usr/bin/env python3
"""📌 Python版・Go版・Rust版を同一条件で比べる実測スクリプト

使い方:
  python3 runtimes/rust/bench.py [--go /path/to/asl-go]
                                 [--rust /path/to/asl-rust]
                                 [--runs 11] [--warmup 3]
                                 [--check-runs 7] [--json out.json]
                                 [--no-python] [--cases 名前,...]

比べる相手:
  Python版は PYTHONPATH=src python3 -m asl.cli（--python-bin で差し替え可）、
  Go版・Rust版は引数で渡した単体バイナリ。渡されなかった相手は測らない。

対象ケースと選定理由（examples 全 179 件はいずれも小さいため、
起動＋組み込み関数の呼び出しが支配的になる点に注意）:
  version          --version 起動だけ（最小の起動コスト）
  hello            examples/hello.asl（最小の実行）
  first_steps      分岐・repeat など制御構文の基本
  statistics       統計系の組み込み関数を多数呼ぶ
  sieving          正規表現系を多数呼ぶ（大きめ 1,360 バイト）
  recording        最長クラス 57 行、データ形式変換を多数呼ぶ
  cataloguing      最長クラス 57 行、JSON/CSV/INI/TOML 変換を多数呼ぶ
  trailblazing     最大 1,514 バイト、パス系を多数呼ぶ
  permuting        数列・判定など数学系を多数呼ぶ
  check_all        check で examples 全件を 1 回に構文確認（解析の総量）

測り方:
  ケースごとにウォームアップ後、相手の順序を 1 周ごとに回転させながら
  繰り返し（負荷の偏りが特定の相手に寄らないようにする）、
  壁時計の中央値を代表値とし、同じ周回同士で割った対比率の中央値も
  出す（負荷の波を相殺するため、比率はこちらを主に読む）。
  最大 RSS は子プロセスごとの
  wait4 の rusage（ru_maxrss）から取る。標準入出力は /dev/null、
  作業フォルダはリポジトリ直下、環境変数は PYTHONPATH=src を足した
  同じものを全相手に渡す。開始・終了時の load average も出すので、
  負荷が高いときは絶対値でなく相手同士の比率で読むこと。
"""

import argparse
import json
import os
import pathlib
import signal
import statistics
import subprocess
import sys
import time

ROOT = pathlib.Path(__file__).resolve().parents[2]

# 📌 代表 example（選定理由は冒頭の説明を参照）
EXAMPLES = [
    "first_steps",
    "statistics",
    "sieving",
    "recording",
    "cataloguing",
    "trailblazing",
    "permuting",
]


# 📌 ケース一覧を作る
def build_cases():
    examples = sorted((ROOT / "examples").glob("*.asl"))
    cases = [
        ("version", ["--version"]),
        ("hello", ["run", "examples/hello.asl"]),
    ]
    for name in EXAMPLES:
        cases.append((name, ["run", f"examples/{name}.asl"]))
    cases.append((
        "check_all",
        ["check"] + [f"examples/{p.name}" for p in examples],
    ))
    return cases, len(examples)


# 📌 1 回だけ実行して壁時計と最大 RSS を返す
def run_once(argv, env, timeout):
    """💡 posix_spawn + wait4 で子ごとの rusage を取る"""
    devnull = os.open(os.devnull, os.O_RDWR)
    actions = [
        (os.POSIX_SPAWN_DUP2, devnull, 0),
        (os.POSIX_SPAWN_DUP2, devnull, 1),
        (os.POSIX_SPAWN_DUP2, devnull, 2),
        (os.POSIX_SPAWN_CLOSE, devnull),
    ]
    start = time.perf_counter()
    pid = os.posix_spawn(argv[0], argv, env, file_actions=actions)
    os.close(devnull)

    # 💡 待ちはブロッキングで行い、時間切れだけ割り込みで知らせる
    def on_alarm(signum, frame):
        raise TimeoutError

    old_handler = signal.signal(signal.SIGALRM, on_alarm)
    signal.setitimer(signal.ITIMER_REAL, timeout)
    try:
        _, status, rusage = os.wait4(pid, 0)
        elapsed = time.perf_counter() - start
    except TimeoutError:
        os.kill(pid, signal.SIGKILL)
        os.wait4(pid, 0)
        return None, None, "timeout"
    finally:
        signal.setitimer(signal.ITIMER_REAL, 0)
        signal.signal(signal.SIGALRM, old_handler)
    if not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
        return elapsed, rusage, f"exit={os.waitstatus_to_exitcode(status)}"
    return elapsed, rusage, None


# 📌 ru_maxrss を MiB へ直す（Linux は KiB、macOS はバイト）
def rss_mib(rusage):
    if sys.platform == "darwin":
        return rusage.ru_maxrss / (1024 * 1024)
    return rusage.ru_maxrss / 1024


# 📌 相手の素性（版・大きさ）を 1 回だけ確かめる
def describe(name, argv, env):
    info = {"name": name, "argv": argv}
    try:
        proc = subprocess.run(
            argv + ["--version"], capture_output=True, text=True,
            cwd=ROOT, env=env, timeout=30,
        )
        info["version"] = (proc.stdout or proc.stderr).strip()
    except (OSError, subprocess.TimeoutExpired) as e:
        info["version"] = f"取得失敗: {e}"
    exe = pathlib.Path(argv[0])
    if exe.is_file():
        info["binary_bytes"] = exe.stat().st_size
    return info


# 📌 中央値などの要約を作る
def summarize(samples):
    times = [s[0] * 1000 for s in samples]
    rss = [rss_mib(s[1]) for s in samples]
    times_sorted = sorted(times)
    return {
        "runs": len(times),
        "median_ms": statistics.median(times),
        "min_ms": times_sorted[0],
        "mean_ms": statistics.fmean(times),
        "stdev_ms": statistics.pstdev(times) if len(times) > 1 else 0.0,
        "p90_ms": times_sorted[min(len(times) - 1,
                                    int(len(times) * 0.9))],
        "rss_median_mib": statistics.median(rss),
        "rss_max_mib": max(rss),
        "times_ms": times,
    }


# 📌 1 ケースを全相手で測る（順序を回転させる）
def bench_case(case_name, case_args, impls, env, warmup, runs, timeout,
               rotation):
    samples = {name: [] for name, _ in impls}
    failures = {name: [] for name, _ in impls}
    # 💡 同じ周回同士の対比率用（負荷の波を相殺する）
    round_times = []
    load_start = os.getloadavg()
    for round_no in range(warmup + runs):
        order = impls[(rotation + round_no) % len(impls):] + \
            impls[:(rotation + round_no) % len(impls)]
        this_round = {}
        for name, argv in order:
            elapsed, rusage, error = run_once(
                argv + case_args, env, timeout)
            if error is not None:
                failures[name].append(error)
            elif round_no >= warmup:
                samples[name].append((elapsed, rusage))
                this_round[name] = elapsed
        if round_no >= warmup:
            round_times.append(this_round)
    result = {
        "case": case_name,
        "args": case_args if case_name != "check_all"
        else ["check", f"examples/*.asl ({len(case_args) - 1} 件)"],
        "loadavg_start": load_start,
        "loadavg_end": os.getloadavg(),
        "impls": {},
    }
    for name, _ in impls:
        entry = {"failures": failures[name]}
        if samples[name]:
            entry.update(summarize(samples[name]))
        paired = [r[name] / r["python"] for r in round_times
                   if name in r and "python" in r]
        if paired:
            entry["paired_ratio_vs_python"] = statistics.median(paired)
            entry["paired_ratios_vs_python"] = paired
        result["impls"][name] = entry
    return result


# 📌 結果表を表示する
def print_table(results, impl_names):
    print()
    print(f"{'ケース':<14}{'相手':<9}{'中央値ms':>10}{'最小ms':>10}"
          f"{'p90ms':>10}{'±標準偏差':>11}{'RSS中央MiB':>12}"
          f"{'RSS最大MiB':>12}{'対Py中央値':>11}{'対Py対比率':>11}"
          f"{'失敗':>6}")
    for result in results:
        base = result["impls"].get("python", {}).get("median_ms")
        for name in impl_names:
            entry = result["impls"][name]
            if "median_ms" not in entry:
                print(f"{result['case']:<14}{name:<9}"
                      f"{'測定なし':>10}  失敗={entry['failures']}")
                continue
            ratio = f"{entry['median_ms'] / base:.3f}x" if base else "-"
            paired = entry.get("paired_ratio_vs_python")
            paired = f"{paired:.3f}x" if paired else "-"
            print(f"{result['case']:<14}{name:<9}"
                  f"{entry['median_ms']:>10.2f}{entry['min_ms']:>10.2f}"
                  f"{entry['p90_ms']:>10.2f}{entry['stdev_ms']:>11.2f}"
                  f"{entry['rss_median_mib']:>12.2f}"
                  f"{entry['rss_max_mib']:>12.2f}{ratio:>11}{paired:>11}"
                  f"{len(entry['failures']):>6}")
        print()


def main():
    # 💡 長い計測でも進捗がすぐ見えるようにする
    sys.stdout.reconfigure(line_buffering=True)
    parser = argparse.ArgumentParser(
        description="Python版・Go版・Rust版の同一条件実測")
    parser.add_argument("--go", default="",
                        help="asl-go バイナリのパス")
    parser.add_argument("--rust", default="",
                        help="asl-rust バイナリのパス")
    parser.add_argument("--no-python", action="store_true",
                        help="Python版を測らない")
    parser.add_argument("--python-bin", default=sys.executable,
                        help="Python版に使う python3（既定は実行中のもの）")
    parser.add_argument("--runs", type=int, default=11,
                        help="通常ケースの計測回数（既定 11）")
    parser.add_argument("--check-runs", type=int, default=7,
                        help="check_all の計測回数（既定 7）")
    parser.add_argument("--warmup", type=int, default=3,
                        help="ウォームアップ回数（既定 3）")
    parser.add_argument("--timeout", type=float, default=60.0,
                        help="1 回あたりの時間切れ秒数（既定 60）")
    parser.add_argument("--cases", default="",
                        help="測るケース名をカンマ区切りで絞る")
    parser.add_argument("--json", default="",
                        help="生データを含む結果を JSON へ書く")
    args = parser.parse_args()

    impls = []
    if not args.no_python:
        impls.append(("python",
                      [args.python_bin, "-m", "asl.cli"]))
    if args.go:
        impls.append(("go", [str(pathlib.Path(args.go).resolve())]))
    if args.rust:
        impls.append(("rust", [str(pathlib.Path(args.rust).resolve())]))
    if not impls:
        parser.error("測る相手がありません（--go / --rust を渡すか"
                     " Python版を有効にしてください）")
    for name, argv in impls:
        if name != "python" and not pathlib.Path(argv[0]).is_file():
            parser.error(f"{name} バイナリがありません: {argv[0]}")

    env = dict(os.environ)
    env["PYTHONPATH"] = str(ROOT / "src")

    cases, example_count = build_cases()
    if args.cases:
        wanted = set(args.cases.split(","))
        cases = [c for c in cases if c[0] in wanted]
        if not cases:
            parser.error(f"該当ケースがありません: {args.cases}")

    os.chdir(ROOT)
    print(f"作業フォルダ: {ROOT}")
    print(f"examples: {example_count} 件 / CPU: {os.cpu_count()} / "
          f"loadavg 開始: {tuple(round(x, 2) for x in os.getloadavg())}")
    print(f"ウォームアップ {args.warmup} 回 + 計測 {args.runs} 回"
          f"（check_all は {args.check_runs} 回）、順序回転あり")
    infos = [describe(name, argv, env) for name, argv in impls]
    for info in infos:
        size = (f" / {info['binary_bytes'] / 1024 / 1024:.2f} MiB"
                if "binary_bytes" in info else "")
        print(f"  {info['name']}: {' '.join(info['argv'])}"
              f" -> {info['version']}{size}")

    results = []
    for index, (case_name, case_args) in enumerate(cases):
        runs = args.check_runs if case_name == "check_all" else args.runs
        print(f"測定中: {case_name} ...", flush=True)
        results.append(bench_case(
            case_name, case_args, impls, env,
            args.warmup, runs, args.timeout, rotation=index))

    print_table(results, [name for name, _ in impls])
    print(f"loadavg 終了: {tuple(round(x, 2) for x in os.getloadavg())}"
          f" / CPU: {os.cpu_count()}")
    print("注: 負荷が高いときは絶対値でなく対Python比率で読むこと。"
          "examples は小さいため起動コストが支配的。")

    if args.json:
        payload = {
            "root": str(ROOT),
            "example_count": example_count,
            "cpu_count": os.cpu_count(),
            "warmup": args.warmup,
            "runs": args.runs,
            "check_runs": args.check_runs,
            "impls": infos,
            "results": results,
        }
        pathlib.Path(args.json).write_text(
            json.dumps(payload, ensure_ascii=False, indent=2),
            encoding="utf-8")
        print(f"JSON: {args.json}")

    failed = any(entry["failures"]
                 for result in results
                 for entry in result["impls"].values())
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
