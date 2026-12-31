![aurorasauce banner: a bowl of sauce with aurora-colored steam and tomatoes](assets/aurorasauce-banner.jpg)

# 🍅 Aurora Sauce Language

[日本語](README.md) | [English](README.en.md)

A small, cooking-themed programming language for learning, implemented
in Python.

> Code it. Mix it. Taste it.

| Item | Detail |
|---|---|
| Status | In development (pre-alpha; the language is not yet stable) |
| Official site | https://aurorasauce.vercel.app |
| Source | GitHub (`aurora-sauce/aurorasauce`) |
| Implementation | Standalone binary (Go / Rust) / Python 3.11+ |
| Changelog | [CHANGELOG.md](CHANGELOG.md) |

The Japanese README ([README.md](README.md)) carries the full,
phase-by-phase feature list. This page is the English overview; where
the two differ in detail, the Japanese list and `ARCHITECTURE.md` are
the reference.

## 📖 Overview

Aurora Sauce Language (ASL) is a tiny interpreter — lexer, parser and
evaluator — built around a cooking metaphor: variables are added with
`add`, functions are `recipe`s, and a function returns a value with
`serve`. It is an early-stage learning project, so the language and
its implementation can still change. User-facing messages and error
messages are in Japanese.

## ✨ Features

- **Basics**: `say "...";` output, comments, strings, and syntax
  errors with line numbers
- **Variables and arithmetic**: `add name = expression;`, assignment,
  numbers, `+ - * / %`, parentheses, string concatenation
- **Control flow**: `if` / `else` with comparisons (`== != < <= > >=`,
  conditions must be booleans), `repeat N { ... }`, `while` with
  `break` / `continue`, and `try { ... } rescue { ... }` error
  handling (optionally binding the error message)
- **Recipes (functions)**: `recipe name(args) { ... }`, calls in both
  expression and statement position, `serve value;` returns, local
  scope for arguments and `add`ed variables, recursion
- **Interaction**: `ask "question"` reads a line as a string, and
  `asl repl` runs statements interactively, keeping variables and
  recipes across lines (multi-line blocks supported, `:quit` to exit,
  `:help` for help)
- **Data types**: lists (`[1, 2, 3]`, indexing, `count` / `push` /
  `pop`) and dictionaries (`{"egg": 2}`, string keys, `keys` /
  `values` / `has` / `remove`), passed by reference
- **Built-in library**, grown phase by phase and covered by the
  examples: string handling (sevenths, not-exact-length words
  and lines, adjacent length products), formatting,
  numeric conversion,
  rounding and math, integer sequences (figurate and Kaprekar
  numbers, derangements, Euler up/down numbers) and ratio
  conversions (down to parts per sextillion),
  seeded randomness, sorting, set operations,
  date/time (period months, elapsed and remaining weeks,
  elapsed business and weekend days),
  file and path sixths, not-exactly extraction and size bounds,
  JSON / CSV and other data
  formats, regular expressions, hashing and encoding, and statistics
- **Programs**: splitting code across files (imports), command-line
  arguments, reading environment variables, and waiting/sleeping

See [examples/README.md](examples/README.md) for a purpose-based
reading order over the 179 samples, and
[README.md](README.md) for the complete feature list.

## 📝 Usage

```bash
asl run examples/hello.asl
asl run examples/pancake.asl
asl run examples/chat.asl
asl repl
asl check examples/hello.asl
```

`examples/hello.asl` is the smallest program:

```asl
say "Hello, Aurora!";
```

`asl check file.asl ...` only lexes and parses the given files
without running them, reports every failure, and exits non-zero if
any file fails. Undefined variable and recipe errors suggest close
defined names when there are any (for example, `sugarr` suggests
`sugar`).

In `asl repl`, enter one statement at a time. A bare expression such
as `1 + 2` prints its value, the trailing `;` may be omitted,
multi-line blocks (`if` / `repeat` / `recipe` / `try` / `while`) are
read until the closing brace, `else` may start on the next line (an
`if` without `else` is confirmed with a blank line), and the session
continues after an error. `:quit` (or end of input) exits; `:help` shows usage.

## 🎮 Try it in the browser

The official site has a
[playground](https://aurorasauce.vercel.app/playground.html) that runs
a subset of the language (basic syntax and common built-ins) entirely
in the page. Nothing is sent anywhere. File access, `import`, and the
full built-in library need the installed `asl` command.

## 🚀 Install

Recommended: the standalone binary (no Python needed).
Download `asl-go-<os>-<arch>` (Go) or `asl-rust-<os>-<arch>`
(Rust) for your platform
(linux/amd64, linux/arm64, windows/amd64, darwin/arm64) from the
[GitHub Releases](https://github.com/aurora-sauce/aurorasauce/releases)
page and run it directly. Either one is the full `asl` command —
`run` / `repl` / `check` / `format` / `lsp` and all built-ins —
in a single file. See
[runtimes/go/README.md](runtimes/go/README.md) and
[runtimes/rust/README.md](runtimes/rust/README.md) for details.

```bash
./asl-go-linux-amd64 --version
./asl-go-linux-amd64 run examples/hello.asl
# Rust build, same CLI:
./asl-rust-linux-amd64 run examples/hello.asl
```

From PyPI (Python 3.11+):

```bash
python -m pip install aurora-sauce-language
asl --version
```

From source (development build):

```bash
git clone https://github.com/aurora-sauce/aurorasauce.git
cd aurorasauce
python -m pip install .
asl run examples/hello.asl
```

The core is published on
[PyPI](https://pypi.org/project/aurora-sauce-language/) and also
distributed as wheel / sdist files on
[GitHub Releases](https://github.com/aurora-sauce/aurorasauce/releases).
To install a development build from git instead, use
`python -m pip install "git+https://github.com/aurora-sauce/aurorasauce.git@main"`.
The VS Code extension is on the
[Marketplace](https://marketplace.visualstudio.com/items?itemName=i-mabu.aurorasauce)
and as a VSIX on the
[extension repository's releases](https://github.com/aurora-sauce/vscode-aurorasauce/releases);
see [PUBLISHING.md](PUBLISHING.md) for the publishing procedure.
A standalone `asl-go` binary (Go, statically linked, language core)
is attached to [GitHub Releases](https://github.com/aurora-sauce/aurorasauce/releases)
for running `.asl` files without Python; see
[runtimes/go/README.md](runtimes/go/README.md) for its scope
(the Python implementation remains canonical).

## 🧩 Editor support

- VS Code: install from the
  [Marketplace](https://marketplace.visualstudio.com/items?itemName=i-mabu.aurorasauce)
  (`i-mabu.aurorasauce`), or install `aurorasauce-vscode-0.1.1.vsix`
  from the
  [extension repository's GitHub Release](https://github.com/aurora-sauce/vscode-aurorasauce/releases)
  (**Extensions: Install from VSIX...**) for highlighting,
  snippets, completion, hover, diagnostics via `asl check`,
  formatting, and document symbols. See
  [vscode-aurorasauce](https://github.com/aurora-sauce/vscode-aurorasauce).
- Other editors: `asl lsp` starts a language server over stdio
  (diagnostics, completion, hover, formatting, document symbols).
  It never connects anywhere and reads no secrets.
- `asl format --check file.asl ...` checks indentation;
  `asl format --write file.asl ...` rewrites in place. Without a
  flag it prints the formatted source.

## 🧪 Samples and reading order

There are 179 samples in `examples/`. Start with the purpose-based
reading order in [examples/README.md](examples/README.md)
(first steps, widening your writing, finding built-ins) instead of
reading them alphabetically.

## 💡 Errors and "did you mean"

Errors carry a line number and a Japanese message. Mistyped variable,
recipe, dictionary-key, and keyword names get close-name suggestions
(for example `sugarr` suggests `sugar`, and `sya` suggests `say`).
`asl check file.asl ...` lexes and parses without running, reports
every failure, and exits non-zero if any file fails. In the REPL,
`:help` lists every built-in.

## 🧭 Language at a glance

| Form | Meaning |
|---|---|
| `say expression;` | print a value |
| `add name = expression;` | define a variable |
| `name = expression;` | assign |
| `if condition { ... } else { ... }` | branch (condition must be boolean) |
| `repeat N { ... }` / `while condition { ... }` | loops (`break` / `continue`) |
| `recipe name(args) { ... serve value; }` | define a function |
| `ask "question"` | read a line as a string |
| `try { ... } rescue error { ... }` | catch a runtime error |
| `import "file.asl";` | split code across files |
| `[1, 2, 3]` / `{"egg": 2}` | lists and dictionaries |
| `# comment` | comment to end of line |

## 🛠️ Development setup

```bash
python -m venv .venv
# macOS / Linux
source .venv/bin/activate
# Windows PowerShell
.venv\Scripts\Activate.ps1
python -m pip install -e ".[dev]"
```

## 🧪 Development and tests

Full verification (tests, coverage, lint, dependency audit, build):

```sh
python scripts/verify.py
# Skip only the audit, e.g. when offline
python scripts/verify.py --skip-audit
```

Or step by step:

```bash
python -m pip install -e ".[dev]"
python -m pytest -q
ruff check .
python -m pip_audit --skip-editable .
python -m build
```

Tests run with a 90% coverage floor. The audit covers the project's
dependencies only, not the environment's pip itself.

One-command build (dependency install through full verification):

```sh
./build.sh
# Windows
build.bat
```

## 🔗 Related documents

Most project documents are currently written in Japanese.

- [Development guide](DEVELOPMENT.md)
- [Testing policy](TESTING.md)
- [Architecture](ARCHITECTURE.md)
- [Design and decision log](DESIGN.md)
- [Security](SECURITY.en.md) ([日本語](SECURITY.md))
- [Contributing](CONTRIBUTING.en.md) ([日本語](CONTRIBUTING.md))
- [Roadmap](ROADMAP.md)
- [Changelog](CHANGELOG.md)

## 📄 License

Aurora Sauce Language is licensed under the
[Apache License, Version 2.0](LICENSE).
