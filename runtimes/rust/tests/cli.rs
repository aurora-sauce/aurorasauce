// 📌 CLI相当・拡張組み込みのテスト
// 💡 期待値はPython版・Go版と一致確認済みのものを使う

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

// 💡 バイナリを実行して（終了コード, 標準出力, 標準誤差）を返す
fn run_cli(stdin: &str, args: &[&str]) -> (i32, String, String) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_asl-rust"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .env("ASL_TEST_ENV", "あり")
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(stdin.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    (
        output.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&output.stdout).to_string(),
        String::from_utf8_lossy(&output.stderr).to_string(),
    )
}

// 💡 一時フォルダへファイルを作る
fn write_file(dir: &std::path::Path, name: &str, content: &str) -> String {
    let path = dir.join(name);
    std::fs::write(&path, content).unwrap();
    path.to_string_lossy().to_string()
}

// 💡 テスト用の一時フォルダ
fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("asl-rust-test-{}-{}", std::process::id(), tag));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn version() {
    let (code, out, _) = run_cli("", &["--version"]);
    assert_eq!(code, 0);
    assert_eq!(out, "asl 2.71.1\n");
}

#[test]
fn no_args() {
    let (code, _, err) = run_cli("", &[]);
    assert_eq!(code, 2);
    assert!(
        err.contains("asl: error: the following arguments are required: command"),
        "{}",
        err
    );
}

#[test]
fn run_with_args() {
    let dir = temp_dir("args");
    let file = write_file(&dir, "a.asl", "say args();\n");
    let (code, out, _) = run_cli("", &["run", &file, "卵", "牛乳"]);
    assert_eq!(code, 0);
    assert_eq!(out, "AURORA: [\"卵\", \"牛乳\"]\n");
}

#[test]
fn run_missing_file() {
    let (code, _, err) = run_cli("", &["run", "nope.asl"]);
    assert_eq!(code, 1);
    assert!(err.contains("nope.asl"), "{}", err);
}

#[test]
fn check() {
    let dir = temp_dir("check");
    let good = write_file(&dir, "good.asl", "say 1;\n");
    let bad = write_file(&dir, "bad.asl", "add = ;\n");
    let (code, out, _) = run_cli("", &["check", &good]);
    assert_eq!(code, 0);
    assert_eq!(out, format!("✅ {}\n", good));
    let (code, _, err) = run_cli("", &["check", &good, &bad]);
    assert_ne!(code, 0);
    assert!(err.contains("bad.asl"), "{}", err);
}

#[test]
fn format() {
    let dir = temp_dir("format");
    let file = write_file(&dir, "a.asl", "if true {\nsay 1;\n}\n");
    let (code, out, _) = run_cli("", &["format", &file]);
    assert_eq!(code, 0);
    assert_eq!(out, "if true {\n  say 1;\n}\n");
    let (code, _, _) = run_cli("", &["format", "--check", &file]);
    assert_ne!(code, 0);
    let (code, _, _) = run_cli("", &["format", "--write", &file]);
    assert_eq!(code, 0);
    assert_eq!(
        std::fs::read_to_string(&file).unwrap(),
        "if true {\n  say 1;\n}\n"
    );
    let (code, _, _) = run_cli("", &["format", "--check", &file]);
    assert_eq!(code, 0);
    // 💡 --checkと--writeは排他
    let (code, _, err) = run_cli("", &["format", "--check", "--write", &file]);
    assert_eq!(code, 2);
    assert!(err.contains("not allowed with"), "{}", err);
}

#[test]
fn repl() {
    let (code, out, _) = run_cli("add x = 3;\nsay x * 2;\n1 + 2\n:quit\n", &["repl"]);
    assert_eq!(code, 0);
    assert!(out.contains("AURORA: 6"), "{}", out);
    assert!(out.contains("3"), "{}", out);
}

#[test]
fn import() {
    let dir = temp_dir("import");
    write_file(&dir, "b.asl", "add x = 42;\n");
    let main = write_file(&dir, "a.asl", "import \"b\";\nsay x;\n");
    let (code, out, _) = run_cli("", &["run", &main]);
    assert_eq!(code, 0);
    assert_eq!(out, "AURORA: 42\n");
    // 💡 循環取り込みは日本語エラー
    write_file(&dir, "c.asl", "import \"d\";\n");
    write_file(&dir, "d.asl", "import \"c\";\n");
    let cyclic = dir.join("c.asl").to_string_lossy().to_string();
    let (code, _, err) = run_cli("", &["run", &cyclic]);
    assert_eq!(code, 1);
    assert!(err.contains("循環"), "{}", err);
}

#[test]
fn lsp_initialize() {
    let messages = [
        r#"{"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"capabilities": {}}}"#,
        r#"{"jsonrpc": "2.0", "id": 2, "method": "shutdown"}"#,
        r#"{"jsonrpc": "2.0", "method": "exit"}"#,
    ];
    let mut input = String::new();
    for message in messages {
        input.push_str(&format!(
            "Content-Length: {}\r\n\r\n{}",
            message.len(),
            message
        ));
    }
    let (code, out, _) = run_cli(&input, &["lsp"]);
    assert_eq!(code, 0);
    assert!(out.contains("capabilities"), "{}", out);
}

// 💡 拡張組み込みの代表ケース（乱数・符号化・ハッシュ・統計・
// パターン・Unicode・数学・データ形式）
#[test]
fn extended_builtins() {
    let dir = temp_dir("builtins");
    let file = write_file(
        &dir,
        "a.asl",
        r#"
seed(42);
say random_discrete_uniform(1, 100);
say average([10, 20, 30]);
say median([3, 1, 2]);
say to_json({"卵": 2});
say encode_base64("卵");
say decode_base64(encode_base64("卵"));
say hash_sha256("卵");
say pattern_sort_matches("a12b345", "[0-9]+");
say env("ASL_TEST_ENV", "なし");
say upper("straße");
say normalize_text("ｶﾀｶﾅ", "NFKC");
say log(1.6);
say sqrt(2);
say parse_toml("a = 1");
"#,
    );
    let (code, out, err) = run_cli("", &["run", &file]);
    assert_eq!(code, 0, "{}", err);
    let want = "AURORA: 14\n\
        AURORA: 20.0\n\
        AURORA: 2\n\
        AURORA: {\"卵\": 2}\n\
        AURORA: 5Y21\n\
        AURORA: 卵\n\
        AURORA: d9ac2c62ddd765e253c7f9d73bdd636603d5d8424551a1bb90d73a2c6e1ddd71\n\
        AURORA: [\"12\", \"345\"]\n\
        AURORA: あり\n\
        AURORA: STRASSE\n\
        AURORA: カタカナ\n\
        AURORA: 0.47000362924573563\n\
        AURORA: 1.4142135623730951\n\
        AURORA: {\"a\": 1}\n";
    assert_eq!(out, want);
}

// 💡 エラー文言（もしかして候補付き）
#[test]
fn error_suggestion() {
    let dir = temp_dir("suggestion");
    let file = write_file(&dir, "a.asl", "add sugar = 1;\nsay sugarr;\n");
    let (code, _, err) = run_cli("", &["run", &file]);
    assert_eq!(code, 1);
    assert!(err.contains("sugar"), "{}", err);
}
