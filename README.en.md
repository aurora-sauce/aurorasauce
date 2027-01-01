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

| Command | Purpose |
|---|---|
| `asl run examples/hello.asl` | Run a `.asl` file |
| `asl repl` | Interactive session (keeps variables and recipes; `:help`, `:quit`) |
| `asl check file.asl ...` | Lex and parse without running; report all failures |
| `asl format --check file.asl ...` | Check formatting / indentation |
| `asl format --write file.asl ...` | Format files in place |
| `asl lsp` | Start the language server over stdio |
| `asl self-update --check` | Check whether a newer release is available |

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

### Installation options

| Method | Python required | OS | Self-update | Best for |
|---|---|---|---|---|
| One-line installer (`install.sh` / `install.ps1`) | No | macOS / Linux / Windows | Yes (`asl self-update`) | **Recommended**: SHA-256 verified quick setup |
| Standalone binary (Go / Rust) | No | macOS / Linux / Windows | Yes (`asl self-update`) | Offline installs or pinned versions |
| PyPI (`pip`) | Python 3.11+ | Cross-platform | Check & guidance only | Python environments |
| Homebrew / Scoop manifests | No | macOS / Linux / Windows | Package manager | Tap / Bucket management |

### One-line install (recommended)

Both scripts verify downloads against `SHA256SUMS` from [GitHub Releases](https://github.com/aurora-sauce/aurorasauce/releases). Go is the default runtime (matching `packaging/homebrew/asl.rb` and `packaging/scoop/asl.json`); pass `--runtime rust` / `-Runtime rust` to switch to Rust.

**macOS / Linux (`install.sh`)**

```bash
# Default (Go)
curl -fsSL https://raw.githubusercontent.com/aurora-sauce/aurorasauce/main/install.sh | sh

# Rust runtime
curl -fsSL https://raw.githubusercontent.com/aurora-sauce/aurorasauce/main/install.sh | sh -s -- --runtime rust
```

**Windows PowerShell (`install.ps1`)**

```powershell
# Default (Go)
irm https://raw.githubusercontent.com/aurora-sauce/aurorasauce/main/install.ps1 | iex

# Rust runtime
& ([scriptblock]::Create((irm https://raw.githubusercontent.com/aurora-sauce/aurorasauce/main/install.ps1))) -Runtime rust
```

### Installer options

| Action | `install.sh` (macOS / Linux) | `install.ps1` (Windows) | Default |
|---|---|---|---|
| Switch runtime | `--runtime go \| rust` | `-Runtime go \| rust` | `go` |
| Pin version | `--version v2.71.0` | `-Version v2.71.0` | Latest release |
| Change install directory | `--install-dir <path>` | `-InstallDir <path>` | `/usr/local/bin` or `~/.local/bin` / `%LOCALAPPDATA%\Programs\asl\bin` |
| Preview without modifying | `--dry-run` | `-DryRun` | Off |
| Uninstall | `--uninstall` | `-Uninstall` | Off |
| Skip user PATH update | — (prints hint only) | `-NoPath` | Off |

### Supported standalone binaries

Both runtimes ship the full `asl` CLI (`run`, `repl`, `check`, `format`, `lsp`, `self-update`) and built-ins in a single file. See [runtimes/go/README.md](runtimes/go/README.md) and [runtimes/rust/README.md](runtimes/rust/README.md) for details (the Python implementation remains canonical).

| OS | Architecture | Go binary | Rust binary |
|---|---|---|---|
| Linux | x86_64 (`amd64`) | `asl-go-linux-amd64` | `asl-rust-linux-amd64` |
| Linux | ARM64 (`arm64`) | `asl-go-linux-arm64` | `asl-rust-linux-arm64` |
| macOS | Apple Silicon (`arm64`) | `asl-go-darwin-arm64` | `asl-rust-darwin-arm64` |
| Windows | x86_64 (`amd64`) | `asl-go-windows-amd64.exe` | `asl-rust-windows-amd64.exe` |

### Updating (`asl self-update`)

| Command | Behavior |
|---|---|
| `asl self-update --check` | Only check whether a newer version exists |
| `asl self-update` | Verify SHA-256 and replace the standalone binary (`.old` backup on Windows) |
| `asl self-update --runtime go` | Switch the standalone binary to the Go build |
| `asl self-update --runtime rust` | Switch the standalone binary to the Rust build |

In the Python (PyPI) installation, `self-update` does not overwrite files automatically; it checks the latest version and prints the upgrade command (`python -m pip install -U aurora-sauce-language`).

### PyPI, Git, and package manager manifests

| Source | Command / File |
|---|---|
| PyPI (Python 3.11+) | `python -m pip install aurora-sauce-language` |
| Development build (`main`) | `python -m pip install "git+https://github.com/aurora-sauce/aurorasauce.git@main"` |
| Homebrew Formulas (foundation) | [packaging/homebrew/asl.rb](packaging/homebrew/asl.rb) (Go) / [packaging/homebrew/asl-rust.rb](packaging/homebrew/asl-rust.rb) (Rust) |
| Scoop Manifests (foundation) | [packaging/scoop/asl.json](packaging/scoop/asl.json) (Go) / [packaging/scoop/asl-rust.json](packaging/scoop/asl-rust.json) (Rust) |

Each GitHub Release also attaches auto-generated Homebrew Formulas and Scoop Manifests alongside `SHA256SUMS` (via `scripts/generate_manifests.py`). See [PUBLISHING.md](PUBLISHING.md) and [RELEASE.md](RELEASE.md) for publishing steps.

## 🧩 Editor support

| Editor / Tool | Setup / Command | Highlights |
|---|---|---|
| VS Code | [Marketplace](https://marketplace.visualstudio.com/items?itemName=i-mabu.aurorasauce) (`i-mabu.aurorasauce`) or [VSIX release](https://github.com/aurora-sauce/vscode-aurorasauce/releases) ([repo](https://github.com/aurora-sauce/vscode-aurorasauce)) | Highlighting, snippets, completion, hover, `asl check` diagnostics, formatting, document symbols |
| Other editors | `asl lsp` | Language server over stdio (offline, reads no secrets) |
| Format check | `asl format --check file.asl ...` | Check indentation without editing |
| Auto format | `asl format --write file.asl ...` | Rewrite files in place |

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
