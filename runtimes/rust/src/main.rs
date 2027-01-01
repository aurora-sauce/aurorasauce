// 📌 asl-rust 単体実行系の入口
// 💡 Python版（src/asl）を gen.py で変換した gen_*.rs を、
// 💡 標準ライブラリのみのランタイムの上で実行する
// 💡 Pythonは不要で、単体バイナリとして配布できる

#![allow(dead_code)]

mod argparse;
mod attr;
mod builtin;
mod datetime;
mod decimal;
#[allow(non_snake_case)]
mod gen__evaluator_arity;
#[allow(non_snake_case)]
mod gen__evaluator_builtin;
#[allow(non_snake_case)]
mod gen__evaluator_builtin_groups;
#[allow(non_snake_case)]
mod gen__evaluator_collection;
#[allow(non_snake_case)]
mod gen__evaluator_common;
#[allow(non_snake_case)]
mod gen__evaluator_data_format;
#[allow(non_snake_case)]
mod gen__evaluator_date;
#[allow(non_snake_case)]
mod gen__evaluator_dict;
#[allow(non_snake_case)]
mod gen__evaluator_dict_expansion;
#[allow(non_snake_case)]
mod gen__evaluator_encoding;
#[allow(non_snake_case)]
mod gen__evaluator_file;
#[allow(non_snake_case)]
mod gen__evaluator_file_expansion;
#[allow(non_snake_case)]
mod gen__evaluator_json_csv;
#[allow(non_snake_case)]
mod gen__evaluator_list;
#[allow(non_snake_case)]
mod gen__evaluator_list_expansion;
#[allow(non_snake_case)]
mod gen__evaluator_numeric;
#[allow(non_snake_case)]
mod gen__evaluator_numeric_expansion;
#[allow(non_snake_case)]
mod gen__evaluator_pattern;
#[allow(non_snake_case)]
mod gen__evaluator_random;
#[allow(non_snake_case)]
mod gen__evaluator_random_distribution;
#[allow(non_snake_case)]
mod gen__evaluator_statistics;
#[allow(non_snake_case)]
mod gen__evaluator_statistics_calc;
#[allow(non_snake_case)]
mod gen__evaluator_string;
mod gen_ast;
mod gen_cli;
mod gen_evaluator;
mod gen_formatter;
mod gen_init;
mod gen_lexer;
mod gen_lsp;
mod gen_parser;
mod gen_suggestions;
mod gen_tokens;
mod hashx;
mod jsonx;
mod mathx;
mod ops;
mod pathfile;
mod rex;
mod self_update;
mod strmethods;
mod unicode_data;
mod unicodex;
mod value;

pub use argparse::*;
pub use attr::*;
pub use builtin::*;
pub use datetime::*;
pub use decimal::*;
pub use hashx::*;
pub use jsonx::*;
pub use mathx::*;
pub use ops::*;
pub use pathfile::*;
pub use rex::*;
pub use strmethods::*;
pub use unicodex::*;
pub use value::*;

// 💡 モジュールの初期化（依存順）
fn asl_init_all() {
    gen_init::asl_init_init();
    gen_tokens::asl_init_tokens();
    gen_ast::asl_init_ast();
    gen_suggestions::asl_init_suggestions();
    gen_lexer::asl_init_lexer();
    gen_parser::asl_init_parser();
    gen_formatter::asl_init_formatter();
    gen__evaluator_common::asl_init__evaluator_common();
    gen__evaluator_arity::asl_init__evaluator_arity();
    gen__evaluator_builtin_groups::asl_init__evaluator_builtin_groups();
    gen__evaluator_builtin::asl_init__evaluator_builtin();
    gen__evaluator_collection::asl_init__evaluator_collection();
    gen__evaluator_data_format::asl_init__evaluator_data_format();
    gen__evaluator_date::asl_init__evaluator_date();
    gen__evaluator_dict::asl_init__evaluator_dict();
    gen__evaluator_dict_expansion::asl_init__evaluator_dict_expansion();
    gen__evaluator_encoding::asl_init__evaluator_encoding();
    gen__evaluator_file::asl_init__evaluator_file();
    gen__evaluator_file_expansion::asl_init__evaluator_file_expansion();
    gen__evaluator_json_csv::asl_init__evaluator_json_csv();
    gen__evaluator_list::asl_init__evaluator_list();
    gen__evaluator_list_expansion::asl_init__evaluator_list_expansion();
    gen__evaluator_numeric::asl_init__evaluator_numeric();
    gen__evaluator_numeric_expansion::asl_init__evaluator_numeric_expansion();
    gen__evaluator_pattern::asl_init__evaluator_pattern();
    gen__evaluator_random::asl_init__evaluator_random();
    gen__evaluator_random_distribution::asl_init__evaluator_random_distribution();
    gen__evaluator_statistics::asl_init__evaluator_statistics();
    gen__evaluator_statistics_calc::asl_init__evaluator_statistics_calc();
    gen__evaluator_string::asl_init__evaluator_string();
    gen_evaluator::asl_init_evaluator();
    gen_lsp::asl_init_lsp();
    self_update::asl_init_self_update();
    gen_cli::asl_init_cli();
}

// 💡 CLI本体（終了コードを返す）
fn run_cli(argv: Vec<String>) -> i32 {
    py_init_stdio();
    py_set_sys_argv(argv.clone());
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        asl_init_all();
        // 💡 asl.cli:main(argv[1:]) 相当
        let args: Vec<Value> = argv[1..].iter().map(|a| v_string(a.clone())).collect();
        let main_fn = py_load_global(&g_get("cli.main"), "main");
        py_call(&main_fn, &[v_list(args)], &Vec::new())
    }));
    py_flush_stdio();
    match result {
        Ok(value) => {
            if value.is_none() {
                0
            } else {
                py_to_int64(&value) as i32
            }
        }
        Err(payload) => handle_top_level(payload),
    }
}

// 💡 例外クラス名の表示形（Python版トレースバックの最終行相当）
// 💡 組み込み例外は無修飾、asl内部とimportlibの例外は
// 💡 定義モジュールで修飾する（Python版と同じ表記）
fn traceback_class_name(class_name: &str) -> String {
    match class_name {
        "AslRuntimeError" | "InputEndedError" | "_BreakSignal" | "_ContinueSignal"
        | "_ServeSignal" => format!("asl.evaluator.{}", class_name),
        "PackageNotFoundError" => "importlib.metadata.PackageNotFoundError".to_string(),
        _ => class_name.to_string(),
    }
}

// 💡 未捕捉例外をPython版のトレースバック形式で表示する
// 💡 フレーム情報は保持していないため、見出しと最終行のみ。
// 💡 __cause__/__context__が付いていれば連鎖もPython版どおり出す
fn print_traceback(value: &Value, depth: usize) {
    // 💡 連鎖の循環や深すぎる連鎖で止まらなくならないよう上限を付ける
    if depth < 10 {
        if let Value::Obj(obj) = value {
            let (cause, context, suppress) = {
                let data = obj.borrow();
                (
                    data.fields.get("__cause__").cloned(),
                    data.fields.get("__context__").cloned(),
                    matches!(
                        data.fields.get("__suppress_context__"),
                        Some(Value::Bool(true))
                    ),
                )
            };
            if let Some(cause) = cause.filter(|v| !v.is_none()) {
                print_traceback(&cause, depth + 1);
                eprintln!();
                eprintln!(
                    "The above exception was the direct cause of the \
                     following exception:"
                );
                eprintln!();
            } else if !suppress {
                if let Some(context) = context.filter(|v| !v.is_none()) {
                    print_traceback(&context, depth + 1);
                    eprintln!();
                    eprintln!(
                        "During handling of the above exception, another \
                         exception occurred:"
                    );
                    eprintln!();
                }
            }
        }
    }
    eprintln!("Traceback (most recent call last):");
    let class_name = match value {
        Value::Obj(obj) => traceback_class_name(&obj.borrow().class.name),
        _ => py_type_name(value),
    };
    let msg = py_exc_msg(value);
    if msg.is_empty() {
        eprintln!("{}", class_name);
    } else {
        eprintln!("{}: {}", class_name, msg);
    }
}

// 💡 最上位の例外処理（SystemExit・未捕捉例外）
fn handle_top_level(payload: Box<dyn std::any::Any + Send>) -> i32 {
    match payload.downcast::<Value>() {
        Ok(boxed) => {
            let value = *boxed;
            if let Value::Obj(obj) = &value {
                let class_name = obj.borrow().class.name.clone();
                if class_name == "SystemExit" {
                    let code = obj
                        .borrow()
                        .fields
                        .get("code")
                        .cloned()
                        .unwrap_or_else(v_none);
                    if code.is_none() {
                        return 0;
                    }
                    if py_is_int(&code) {
                        return py_to_int64(&code) as i32;
                    }
                    eprintln!("{}", py_str(&code));
                    return 1;
                }
                if class_name == "KeyboardInterrupt" {
                    // 💡 Python版も未捕捉のKeyboardInterruptは
                    // 💡 トレースバック形式で出して終了コード130
                    print_traceback(&value, 0);
                    return 130;
                }
                // 💡 Python版のトレースバック相当
                print_traceback(&value, 0);
                return 1;
            }
            std::panic::panic_any(value);
        }
        Err(payload) => std::panic::resume_unwind(payload),
    }
}

fn main() {
    // 💡 Pythonの例外をpanicで運ぶため、panic表示は抑える
    std::panic::set_hook(Box::new(|_| {}));
    let argv: Vec<String> = std::env::args().collect();
    // 💡 再帰の深さに備えて大きなスタックで実行する
    let child = std::thread::Builder::new()
        .stack_size(512 * 1024 * 1024)
        .spawn(move || run_cli(argv))
        .expect("failed to spawn main thread");
    let code = match child.join() {
        Ok(code) => code,
        Err(payload) => handle_top_level(payload),
    };
    std::process::exit(code);
}

#[cfg(test)]
mod tests {
    use super::*;

    // 💡 ソース文字列を実行して標準出力を返す
    fn run_source(src: &str) -> Result<String, String> {
        py_init_stdio();
        let captured = py_capture_stdout();
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            asl_init_all();
            let lexer = py_call(
                &py_load_global(&g_get("lexer.Lexer"), "Lexer"),
                &[v_string(src.to_string())],
                &Vec::new(),
            );
            let tokens = py_call(&py_attr(&lexer, "tokenize"), &[], &Vec::new());
            let parser = py_call(
                &py_load_global(&g_get("parser.Parser"), "Parser"),
                &[tokens],
                &Vec::new(),
            );
            let program = py_call(&py_attr(&parser, "parse"), &[], &Vec::new());
            let evaluator = py_call(
                &py_load_global(&g_get("evaluator.Evaluator"), "Evaluator"),
                &[],
                &Vec::new(),
            );
            py_call(&py_attr(&evaluator, "evaluate"), &[program], &Vec::new());
        }));
        let output = py_release_stdout(captured);
        match result {
            Ok(()) => Ok(output),
            Err(payload) => match payload.downcast::<Value>() {
                Ok(boxed) => Err(format!("{}: {}", py_type_name(&boxed), py_exc_msg(&boxed))),
                Err(payload) => std::panic::resume_unwind(payload),
            },
        }
    }

    // 💡 sayの出力は「AURORA: 値」形式（Python版・CLIテストと同じ）
    #[test]
    fn hello() {
        assert_eq!(
            run_source("say \"Hello, Aurora!\";").unwrap(),
            "AURORA: Hello, Aurora!\n"
        );
    }

    #[test]
    fn arithmetic_and_recipe() {
        let src = "recipe double(n) { serve n * 2; }\nsay double(21);";
        assert_eq!(run_source(src).unwrap(), "AURORA: 42\n");
    }
}
