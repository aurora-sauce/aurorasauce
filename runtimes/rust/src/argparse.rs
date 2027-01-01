// 📌 argparse相当（cli.pyが使う範囲をPython版の表示に合わせる）
// 💡 Go版pyargparse.goの挙動・ヘルプ文面を忠実に移植する
use crate::*;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

// 📌 Namespace（属性の挿入順も保持する）
pub struct NamespaceData {
    pub attrs: HashMap<String, Value>,
    pub order: Vec<String>,
}

impl NamespaceData {
    // 💡 空のNamespaceを作る
    pub fn new() -> NamespaceData {
        NamespaceData {
            attrs: HashMap::new(),
            order: Vec::new(),
        }
    }

    // 💡 属性を設定する（初出の順序を記録する）
    pub fn set(&mut self, name: &str, value: Value) {
        if !self.attrs.contains_key(name) {
            self.order.push(name.to_string());
        }
        self.attrs.insert(name.to_string(), value);
    }
}

impl Default for NamespaceData {
    fn default() -> Self {
        NamespaceData::new()
    }
}

// 📌 引数定義1件
#[derive(Clone)]
pub struct ArgActionData {
    pub dest: String,
    pub help: String,
    pub nargs: String,  // 💡 "" / "+" / "*" / "?" / "..."（REMAINDER）
    pub action: String, // 💡 store / store_true / store_false / version / help
    pub version: String,
    pub option_strings: Vec<String>,
    pub choices: Vec<String>,
    pub required: bool,
    pub is_subparsers: bool,
    pub sub_parsers: HashMap<String, Rc<RefCell<ArgParserData>>>,
    pub sub_order: Vec<String>,
    pub mutex_group: i64, // 💡 -1: なし
}

impl ArgActionData {
    fn new(mutex_group: i64) -> ArgActionData {
        ArgActionData {
            dest: String::new(),
            help: String::new(),
            nargs: String::new(),
            action: "store".to_string(),
            version: String::new(),
            option_strings: Vec::new(),
            choices: Vec::new(),
            required: false,
            is_subparsers: false,
            sub_parsers: HashMap::new(),
            sub_order: Vec::new(),
            mutex_group,
        }
    }

    // 💡 使用法・ヘルプでの表示名
    pub fn metavar(&self) -> String {
        if self.is_subparsers {
            return format!("{{{}}}", self.sub_order.join(","));
        }
        self.dest.clone()
    }

    // 💡 使用法の中の1要素
    pub fn usage_part(&self) -> String {
        if !self.option_strings.is_empty() {
            // 💡 使用法では最初の名前を使う（-h等）
            let name = &self.option_strings[0];
            let mut part = name.clone();
            if self.action == "store" {
                part.push(' ');
                if !self.choices.is_empty() {
                    part.push_str(&format!("{{{}}}", self.choices.join(",")));
                } else {
                    part.push_str(&self.dest.to_uppercase());
                }
            }
            if self.required {
                return part;
            }
            return format!("[{}]", part);
        }
        match self.nargs.as_str() {
            "+" => return format!("{} [{} ...]", self.metavar(), self.metavar()),
            "*" => return format!("[{} ...]", self.metavar()),
            "?" => return format!("[{}]", self.metavar()),
            "..." => return "...".to_string(),
            _ => {}
        }
        if self.is_subparsers {
            let part = format!("{} ...", self.metavar());
            if self.required {
                return part;
            }
            return format!("[{}]", part);
        }
        self.metavar()
    }
}

// 📌 ArgumentParser本体
pub struct ArgParserData {
    pub prog: String,
    pub description: String,
    pub help_text: String, // 💡 親の一覧表示用（descriptionとは別）
    pub epilog: String,
    pub actions: Vec<ArgActionData>, // 💡 定義順（-h含む）
    pub mutex_count: i64,
}

// 💡 ArgumentParserのデータを作る（-h/--helpは最初に定義される）
pub fn new_arg_parser_data(prog: &str, description: &str, epilog: &str) -> ArgParserData {
    let mut help_action = ArgActionData::new(-1);
    help_action.dest = "help".to_string();
    help_action.action = "help".to_string();
    help_action.option_strings = vec!["-h".to_string(), "--help".to_string()];
    help_action.help = "show this help message and exit".to_string();
    ArgParserData {
        prog: prog.to_string(),
        description: description.to_string(),
        help_text: String::new(),
        epilog: epilog.to_string(),
        actions: vec![help_action],
        mutex_count: 0,
    }
}

// 💡 ArgumentParser値を新規に作る
pub fn py_new_arg_parser(prog: &str, description: &str, epilog: &str) -> Value {
    Value::ArgParser(Rc::new(RefCell::new(new_arg_parser_data(
        prog,
        description,
        epilog,
    ))))
}

impl ArgParserData {
    // 💡 引数定義を追加する（Go版addArgument相当）
    pub fn add_argument(&mut self, args: &[Value], kwargs: &Kwargs, mutex_group: i64) {
        let mut action = ArgActionData::new(mutex_group);
        let names: Vec<String> = args
            .iter()
            .map(|a| a.as_str().unwrap_or_default().to_string())
            .collect();
        if !names.is_empty() && names[0].starts_with('-') {
            action.option_strings = names.clone();
            // 💡 destは長い名前から作る
            for name in &names {
                if let Some(long) = name.strip_prefix("--") {
                    action.dest = long.replace('-', "_");
                }
            }
            if action.dest.is_empty() {
                action.dest = names[0][1..].to_string();
            }
        } else if !names.is_empty() {
            action.dest = names[0].clone();
        }
        if let Some(v) = kw_get(kwargs, "dest") {
            action.dest = v.as_str().unwrap_or_default().to_string();
        }
        if let Some(v) = kw_get(kwargs, "help") {
            if !v.is_none() {
                action.help = v.as_str().unwrap_or_default().to_string();
            }
        }
        if let Some(v) = kw_get(kwargs, "action") {
            action.action = v.as_str().unwrap_or_default().to_string();
        }
        if let Some(v) = kw_get(kwargs, "version") {
            action.version = v.as_str().unwrap_or_default().to_string();
        }
        if let Some(v) = kw_get(kwargs, "nargs") {
            action.nargs = match v.as_str() {
                Some(s) => s.to_string(),
                None => py_to_int64(v).to_string(),
            };
        }
        if let Some(v) = kw_get(kwargs, "required") {
            action.required = py_truthy(v);
        }
        if let Some(v) = kw_get(kwargs, "choices") {
            if !v.is_none() {
                for item in py_iter_items(v) {
                    action.choices.push(py_str(&item));
                }
            }
        }
        self.actions.push(action);
    }

    // 💡 位置引数の定義一覧
    pub fn positionals(&self) -> Vec<ArgActionData> {
        self.actions
            .iter()
            .filter(|a| a.option_strings.is_empty())
            .cloned()
            .collect()
    }

    // 💡 オプション引数の定義一覧
    pub fn optionals(&self) -> Vec<ArgActionData> {
        self.actions
            .iter()
            .filter(|a| !a.option_strings.is_empty())
            .cloned()
            .collect()
    }
}

// 📌 使用法（usage）の組み立て
// 💡 Go版usage相当
pub fn py_argparse_usage(parser: &Rc<RefCell<ArgParserData>>) -> String {
    let (prog, optionals, positionals) = {
        let parser = parser.borrow();
        (
            parser.prog.clone(),
            parser.optionals(),
            parser.positionals(),
        )
    };
    let mut parts: Vec<String> = vec!["usage:".to_string(), prog.clone()];
    let mut seen_mutex: Vec<i64> = Vec::new();
    for action in &optionals {
        if action.mutex_group >= 0 {
            if seen_mutex.contains(&action.mutex_group) {
                continue;
            }
            seen_mutex.push(action.mutex_group);
            let names: Vec<String> = optionals
                .iter()
                .filter(|b| b.mutex_group == action.mutex_group)
                .map(|b| {
                    b.usage_part()
                        .trim_matches(|c| c == '[' || c == ']')
                        .to_string()
                })
                .collect();
            parts.push(format!("[{}]", names.join(" | ")));
            continue;
        }
        parts.push(action.usage_part());
    }
    for action in &positionals {
        parts.push(action.usage_part());
    }
    let line = parts.join(" ");
    // 💡 長い場合は折り返す（argparseと同じ字下げ）
    let width = py_term_width() as i64 - 2;
    if line.chars().count() as i64 <= width {
        return line + "\n";
    }
    let indent = " ".repeat("usage: ".len() + prog.len() + 1);
    let wrapped = py_text_wrap(
        &parts[2..].join(" "),
        (width - indent.len() as i64).max(1) as usize,
    );
    let mut out: Vec<String> = vec![format!("usage: {} {}", prog, wrapped[0])];
    for line in &wrapped[1..] {
        out.push(format!("{}{}", indent, line));
    }
    out.join("\n") + "\n"
}

// 💡 textwrap相当の折り返し（空白区切り・長い語は分割）
pub fn py_text_wrap(text: &str, width: usize) -> Vec<String> {
    let width = width.max(1);
    let mut lines: Vec<String> = Vec::new();
    let mut current = String::new();
    for word in text.split_whitespace() {
        let mut word = word.to_string();
        while word.chars().count() > width {
            if !current.is_empty() {
                lines.push(std::mem::take(&mut current));
            }
            let head: String = word.chars().take(width).collect();
            lines.push(head);
            word = word.chars().skip(width).collect();
        }
        if current.is_empty() {
            current = word;
        } else if current.chars().count() + 1 + word.chars().count() <= width {
            current.push(' ');
            current.push_str(&word);
        } else {
            lines.push(std::mem::take(&mut current));
            current = word;
        }
    }
    if !current.is_empty() || lines.is_empty() {
        lines.push(current);
    }
    lines
}

// 💡 端末幅（COLUMNS優先、無ければOSへ問い合わせ、最後は80）
pub fn py_term_width() -> usize {
    if let Ok(value) = std::env::var("COLUMNS") {
        if let Ok(n) = value.parse::<usize>() {
            if n > 0 {
                return n;
            }
        }
    }
    let n = py_term_width_os();
    if n > 0 {
        return n;
    }
    80
}

// 💡 OSから端末幅を取る（取れなければ0）
fn py_term_width_os() -> usize {
    #[cfg(unix)]
    {
        // 💡 ioctl(1, TIOCGWINSZ)でwinsizeを読む
        #[repr(C)]
        struct Winsize {
            rows: u16,
            cols: u16,
            xpix: u16,
            ypix: u16,
        }
        extern "C" {
            fn ioctl(fd: i32, request: usize, ...) -> i32;
        }
        // 💡 TIOCGWINSZはLinuxで0x5413、macOSで0x40087468
        #[cfg(target_os = "macos")]
        const TIOCGWINSZ: usize = 0x40087468;
        #[cfg(not(target_os = "macos"))]
        const TIOCGWINSZ: usize = 0x5413;
        let mut ws = Winsize {
            rows: 0,
            cols: 0,
            xpix: 0,
            ypix: 0,
        };
        let result = unsafe { ioctl(1, TIOCGWINSZ, &mut ws as *mut Winsize) };
        if result != 0 {
            return 0;
        }
        ws.cols as usize
    }
    #[cfg(windows)]
    {
        // 💡 GetConsoleScreenBufferInfoで表示範囲の幅を読む
        #[repr(C)]
        struct Coord {
            x: i16,
            y: i16,
        }
        #[repr(C)]
        struct SmallRect {
            left: i16,
            top: i16,
            right: i16,
            bottom: i16,
        }
        #[repr(C)]
        struct ConsoleScreenBufferInfo {
            size: Coord,
            cursor_position: Coord,
            attributes: u16,
            window: SmallRect,
            maximum_window_size: Coord,
        }
        extern "system" {
            fn GetStdHandle(std_handle: u32) -> isize;
            fn GetConsoleScreenBufferInfo(handle: isize, info: *mut ConsoleScreenBufferInfo)
                -> i32;
        }
        // 💡 STD_OUTPUT_HANDLE = -11
        let handle = unsafe { GetStdHandle((-11i32) as u32) };
        let mut info = ConsoleScreenBufferInfo {
            size: Coord { x: 0, y: 0 },
            cursor_position: Coord { x: 0, y: 0 },
            attributes: 0,
            window: SmallRect {
                left: 0,
                top: 0,
                right: 0,
                bottom: 0,
            },
            maximum_window_size: Coord { x: 0, y: 0 },
        };
        let result = unsafe { GetConsoleScreenBufferInfo(handle, &mut info) };
        if result == 0 {
            return 0;
        }
        (info.window.right - info.window.left + 1).max(0) as usize
    }
    #[cfg(not(any(unix, windows)))]
    {
        0
    }
}

// 📌 ヘルプ本文
// 💡 Go版formatHelp相当
pub fn py_argparse_format_help(parser: &Rc<RefCell<ArgParserData>>) -> String {
    let width = (py_term_width() as i64 - 2).max(1) as usize;
    let (description, epilog, positionals, optionals) = {
        let parser = parser.borrow();
        (
            parser.description.clone(),
            parser.epilog.clone(),
            parser.positionals(),
            parser.optionals(),
        )
    };
    let mut out = String::new();
    out.push_str(&py_argparse_usage(parser));
    if !description.is_empty() {
        out.push('\n');
        for line in py_text_wrap(&description, width) {
            out.push_str(&line);
            out.push('\n');
        }
    }
    // 💡 見出し位置の計算（argparse: 最大24）
    let mut action_max = 0usize;
    let mut measure = |header: &str| {
        let len = header.chars().count();
        if len > action_max {
            action_max = len;
        }
    };
    for action in &positionals {
        measure(&format!("  {}", action.metavar()));
        if action.is_subparsers {
            for name in &action.sub_order {
                measure(&format!("    {}", name));
            }
        }
    }
    for action in &optionals {
        let mut header = action.option_strings.join(", ");
        if action.action == "store" && !action.choices.is_empty() {
            header.push_str(&format!(" {{{}}}", action.choices.join(",")));
        }
        measure(&format!("  {}", header));
    }
    let mut help_position = action_max + 2;
    if help_position > 24 {
        help_position = 24;
    }
    let write_action = |out: &mut String, header: &str, help: &str| {
        if help.is_empty() {
            out.push_str(header);
            out.push('\n');
            return;
        }
        let text_width = width.saturating_sub(help_position).max(1);
        let lines = py_text_wrap(help, text_width);
        let header_len = header.chars().count();
        let rest: &[String] = if header_len + 2 <= help_position {
            out.push_str(header);
            out.push_str(&" ".repeat(help_position - header_len));
            out.push_str(&lines[0]);
            out.push('\n');
            &lines[1..]
        } else {
            out.push_str(header);
            out.push('\n');
            &lines[..]
        };
        for line in rest {
            out.push_str(&" ".repeat(help_position));
            out.push_str(line);
            out.push('\n');
        }
    };
    if !positionals.is_empty() {
        out.push_str("\npositional arguments:\n");
        for action in &positionals {
            write_action(&mut out, &format!("  {}", action.metavar()), &action.help);
            if action.is_subparsers {
                for name in &action.sub_order {
                    let sub_help = action
                        .sub_parsers
                        .get(name)
                        .map(|sub| sub.borrow().help_text.clone())
                        .unwrap_or_default();
                    write_action(&mut out, &format!("    {}", name), &sub_help);
                }
            }
        }
    }
    if !optionals.is_empty() {
        out.push_str("\noptions:\n");
        for action in &optionals {
            let mut help = action.help.clone();
            if action.action == "version" && help.is_empty() {
                help = "show program's version number and exit".to_string();
            }
            let mut header = action.option_strings.join(", ");
            if action.action == "store" && !action.choices.is_empty() {
                header.push_str(&format!(" {{{}}}", action.choices.join(",")));
            }
            write_action(&mut out, &format!("  {}", header), &help);
        }
    }
    if !epilog.is_empty() {
        out.push('\n');
        for line in py_text_wrap(&epilog, width) {
            out.push_str(&line);
            out.push('\n');
        }
    }
    out
}

// 📌 終了・エラー表示
// 💡 Go版exitWith相当（SystemExitを投げる）
pub fn py_argparse_exit(_parser: &Rc<RefCell<ArgParserData>>, status: i64, message: &str) -> ! {
    if !message.is_empty() {
        if status == 0 {
            py_write_stdout(message);
        } else {
            py_write_stderr(message);
        }
    }
    py_raise_system_exit(v_int(status))
}

// 💡 Go版errorExit相当（usageとエラーを標準エラーへ出して終了コード2）
pub fn py_argparse_error(parser: &Rc<RefCell<ArgParserData>>, message: &str) -> ! {
    py_write_stderr(&py_argparse_usage(parser));
    let prog = parser.borrow().prog.clone();
    py_write_stderr(&format!("{}: error: {}\n", prog, message));
    py_argparse_exit(parser, 2, "")
}

// 💡 標準出力へ書いて流す（sys.stdoutのwrite/flush経由）
pub fn py_write_stdout(s: &str) {
    let stdout = py_stdout();
    py_call(
        &py_attr(&stdout, "write"),
        &[v_string(s.to_string())],
        &Vec::new(),
    );
    py_call(&py_attr(&stdout, "flush"), &[], &Vec::new());
}

// 💡 標準エラー出力へ書いて流す
pub fn py_write_stderr(s: &str) {
    let stderr = py_stderr();
    py_call(
        &py_attr(&stderr, "write"),
        &[v_string(s.to_string())],
        &Vec::new(),
    );
    py_call(&py_attr(&stderr, "flush"), &[], &Vec::new());
}

// 📌 解析
// 💡 Go版parseArgs相当（余りがあればエラー）
pub fn py_argparse_parse_args(parser: &Rc<RefCell<ArgParserData>>, argv: &[String]) -> Value {
    let namespace = Rc::new(RefCell::new(NamespaceData::new()));
    let mut extras: Vec<String> = Vec::new();
    py_argparse_parse_into(parser, argv, &namespace, &mut extras);
    if !extras.is_empty() {
        py_argparse_error(
            parser,
            &format!("unrecognized arguments: {}", extras.join(" ")),
        );
    }
    Value::Namespace(namespace)
}

// 💡 既定値を入れる（Go版setDefaults相当）
fn py_argparse_set_defaults(
    parser: &Rc<RefCell<ArgParserData>>,
    namespace: &Rc<RefCell<NamespaceData>>,
) {
    let actions = parser.borrow().actions.clone();
    let mut namespace = namespace.borrow_mut();
    for action in &actions {
        if action.action == "help" || action.action == "version" {
            continue;
        }
        if namespace.attrs.contains_key(&action.dest) {
            continue;
        }
        let value = match action.action.as_str() {
            "store_true" => v_bool(false),
            "store_false" => v_bool(true),
            _ => Value::None,
        };
        namespace.set(&action.dest, value);
    }
}

// 💡 オプションらしい文字列か（負数は位置引数として扱う）
fn is_option_like(arg: &str) -> bool {
    let bytes = arg.as_bytes();
    if bytes.len() < 2 || bytes[0] != b'-' {
        return false;
    }
    if bytes[1].is_ascii_digit() {
        return false;
    }
    true
}

// 💡 --name=value形式を分ける
fn split_option(arg: &str) -> (String, Option<String>) {
    if arg.starts_with("--") {
        if let Some(index) = arg.find('=') {
            return (arg[..index].to_string(), Some(arg[index + 1..].to_string()));
        }
    }
    (arg.to_string(), None)
}

// 💡 省略形も含めてオプションを探す（Go版findOptional相当）
fn py_argparse_find_optional(
    parser: &Rc<RefCell<ArgParserData>>,
    name: &str,
) -> Option<ArgActionData> {
    let optionals = parser.borrow().optionals();
    for action in &optionals {
        if action.option_strings.iter().any(|n| n == name) {
            return Some(action.clone());
        }
    }
    if name.starts_with("--") {
        let mut matches: Vec<ArgActionData> = Vec::new();
        let mut match_names: Vec<String> = Vec::new();
        for action in &optionals {
            for option_name in &action.option_strings {
                if option_name.starts_with(name) {
                    matches.push(action.clone());
                    match_names.push(option_name.clone());
                }
            }
        }
        if matches.len() == 1 {
            return Some(matches[0].clone());
        }
        if matches.len() > 1 {
            py_argparse_error(
                parser,
                &format!(
                    "ambiguous option: {} could match {}",
                    name,
                    match_names.join(", ")
                ),
            );
        }
    }
    None
}

// 💡 解析本体。認識できなかった引数はextrasへ積む（Go版parseInto相当）
pub fn py_argparse_parse_into(
    parser: &Rc<RefCell<ArgParserData>>,
    argv: &[String],
    namespace: &Rc<RefCell<NamespaceData>>,
    extras: &mut Vec<String>,
) {
    py_argparse_set_defaults(parser, namespace);
    let positionals = parser.borrow().positionals();
    let mut pos_index = 0usize;
    let mut seen_mutex: HashMap<i64, ArgActionData> = HashMap::new();
    let mut only_positional = false;
    let mut i = 0usize;
    while i < argv.len() {
        let arg = argv[i].clone();
        if !only_positional && arg == "--" {
            only_positional = true;
            i += 1;
            continue;
        }
        if !only_positional && is_option_like(&arg) {
            let (name, explicit) = split_option(&arg);
            let action = match py_argparse_find_optional(parser, &name) {
                Some(action) => action,
                None => {
                    // 💡 認識できないオプションは余りとして扱う
                    extras.push(arg);
                    i += 1;
                    continue;
                }
            };
            if action.mutex_group >= 0 {
                if let Some(prev) = seen_mutex.get(&action.mutex_group) {
                    if prev.dest != action.dest || prev.option_strings != action.option_strings {
                        py_argparse_error(
                            parser,
                            &format!(
                                "argument {}: not allowed with argument {}",
                                action.option_strings.last().cloned().unwrap_or_default(),
                                prev.option_strings.last().cloned().unwrap_or_default()
                            ),
                        );
                    }
                }
                seen_mutex.insert(action.mutex_group, action.clone());
            }
            match action.action.as_str() {
                "help" => {
                    py_write_stdout(&py_argparse_format_help(parser));
                    py_argparse_exit(parser, 0, "");
                }
                "version" => {
                    let prog = parser.borrow().prog.clone();
                    let version = action.version.replace("%(prog)s", &prog);
                    py_write_stdout(&format!("{}\n", version));
                    py_argparse_exit(parser, 0, "");
                }
                "store_true" | "store_false" => {
                    if let Some(explicit) = &explicit {
                        py_argparse_error(
                            parser,
                            &format!(
                                "argument {}: ignored explicit argument '{}'",
                                action.option_strings.last().cloned().unwrap_or_default(),
                                explicit
                            ),
                        );
                    }
                    namespace
                        .borrow_mut()
                        .set(&action.dest, v_bool(action.action == "store_true"));
                }
                _ => {
                    // 💡 store
                    let value = if let Some(explicit) = explicit {
                        explicit
                    } else if i + 1 < argv.len() {
                        i += 1;
                        argv[i].clone()
                    } else {
                        py_argparse_error(
                            parser,
                            &format!(
                                "argument {}: expected one argument",
                                action.option_strings.last().cloned().unwrap_or_default()
                            ),
                        );
                    };
                    if !action.choices.is_empty() && !action.choices.iter().any(|c| c == &value) {
                        let quoted: Vec<String> =
                            action.choices.iter().map(|c| format!("'{}'", c)).collect();
                        py_argparse_error(
                            parser,
                            &format!(
                                "argument {}: invalid choice: '{}' (choose from {})",
                                action.option_strings.join("/"),
                                value,
                                quoted.join(", ")
                            ),
                        );
                    }
                    namespace.borrow_mut().set(&action.dest, v_string(value));
                }
            }
            i += 1;
            continue;
        }
        // 💡 位置引数へ割り当てる
        let assigned = py_argparse_assign_positional(
            parser,
            &positionals,
            &mut pos_index,
            argv,
            &mut i,
            &arg,
            &mut only_positional,
            namespace,
            extras,
        );
        if !assigned {
            extras.push(arg);
        }
        i += 1;
    }
    // 💡 必須の確認
    let mut missing: Vec<String> = Vec::new();
    for (index, action) in positionals.iter().enumerate() {
        if action.is_subparsers {
            let value = namespace.borrow().attrs.get(&action.dest).cloned();
            if action.required && value.map(|v| v.is_none()).unwrap_or(true) {
                missing.push(action.dest.clone());
            }
            continue;
        }
        if index < pos_index {
            continue;
        }
        // 💡 REMAINDERは直前の位置引数が埋まっていれば空でよい
        if action.nargs == "..." && index == pos_index {
            namespace.borrow_mut().set(&action.dest, v_list(Vec::new()));
            continue;
        }
        if action.nargs == "*" {
            namespace.borrow_mut().set(&action.dest, v_list(Vec::new()));
            continue;
        }
        missing.push(action.dest.clone());
    }
    if !missing.is_empty() {
        py_argparse_error(
            parser,
            &format!(
                "the following arguments are required: {}",
                missing.join(", ")
            ),
        );
    }
}

// 💡 位置引数1件の割り当て。割り当て先が無ければfalse
// 💡 iは現在位置を指し、消費した分だけ進める（呼び出し側で+1される）
#[allow(clippy::too_many_arguments)]
fn py_argparse_assign_positional(
    parser: &Rc<RefCell<ArgParserData>>,
    positionals: &[ArgActionData],
    pos_index: &mut usize,
    argv: &[String],
    i: &mut usize,
    value: &str,
    only_positional: &mut bool,
    namespace: &Rc<RefCell<NamespaceData>>,
    extras: &mut Vec<String>,
) -> bool {
    if *pos_index >= positionals.len() {
        return false;
    }
    let action = positionals[*pos_index].clone();
    if action.is_subparsers {
        let sub = match action.sub_parsers.get(value) {
            Some(sub) => sub.clone(),
            None => {
                let choices: Vec<String> = action
                    .sub_order
                    .iter()
                    .map(|c| format!("'{}'", c))
                    .collect();
                py_argparse_error(
                    parser,
                    &format!(
                        "argument {}: invalid choice: '{}' (choose from {})",
                        action.dest,
                        value,
                        choices.join(", ")
                    ),
                );
            }
        };
        namespace
            .borrow_mut()
            .set(&action.dest, v_string(value.to_string()));
        let rest: Vec<String> = argv[*i + 1..].to_vec();
        py_argparse_parse_into(&sub, &rest, namespace, extras);
        *i = argv.len();
        *pos_index += 1;
        return true;
    }
    match action.nargs.as_str() {
        "..." => {
            // 💡 残り全部を取り込む
            let items: Vec<Value> = argv[*i..].iter().map(|v| v_string(v.clone())).collect();
            namespace.borrow_mut().set(&action.dest, v_list(items));
            *i = argv.len();
            *pos_index += 1;
            true
        }
        "+" | "*" => {
            // 💡 後続の位置引数とオプションを残して取り込む
            let mut values: Vec<String> = vec![value.to_string()];
            let mut j = *i + 1;
            while j < argv.len() {
                let next = &argv[j];
                if !*only_positional && next == "--" {
                    j += 1;
                    *only_positional = true;
                    continue;
                }
                if !*only_positional
                    && is_option_like(next)
                    && py_argparse_find_optional(parser, next).is_some()
                {
                    break;
                }
                values.push(next.clone());
                j += 1;
            }
            let items: Vec<Value> = values.into_iter().map(v_string).collect();
            namespace.borrow_mut().set(&action.dest, v_list(items));
            *i = j - 1;
            *pos_index += 1;
            true
        }
        _ => {
            namespace
                .borrow_mut()
                .set(&action.dest, v_string(value.to_string()));
            *pos_index += 1;
            true
        }
    }
}

// 📌 モジュール登録
// 💡 Go版pyargparse.goのinit相当
pub fn py_register_argparse_module(attrs: &mut HashMap<String, Value>) {
    attrs.insert("REMAINDER".to_string(), v_str("..."));
    attrs.insert("SUPPRESS".to_string(), v_str("==SUPPRESS=="));
    attrs.insert(
        "ArgumentParser".to_string(),
        v_func(
            "ArgumentParser",
            Rc::new(|_args: &[Value], kwargs: &Kwargs| {
                let mut prog = String::new();
                let mut description = String::new();
                let mut epilog = String::new();
                if let Some(v) = kw_get(kwargs, "prog") {
                    if !v.is_none() {
                        prog = v.as_str().unwrap_or_default().to_string();
                    }
                }
                if let Some(v) = kw_get(kwargs, "description") {
                    if !v.is_none() {
                        description = v.as_str().unwrap_or_default().to_string();
                    }
                }
                if let Some(v) = kw_get(kwargs, "epilog") {
                    if !v.is_none() {
                        epilog = v.as_str().unwrap_or_default().to_string();
                    }
                }
                if prog.is_empty() {
                    let argv = py_sys_argv();
                    if !argv.is_empty() {
                        prog = py_str(&argv[0]);
                    }
                }
                py_new_arg_parser(&prog, &description, &epilog)
            }),
        ),
    );
    attrs.insert(
        "Namespace".to_string(),
        v_func(
            "Namespace",
            Rc::new(|_args: &[Value], kwargs: &Kwargs| {
                let mut namespace = NamespaceData::new();
                for (key, value) in kwargs {
                    namespace.set(key, value.clone());
                }
                Value::Namespace(Rc::new(RefCell::new(namespace)))
            }),
        ),
    );
}

// 📌 属性アクセス（attr担当から呼ばれる）
// 💡 ArgumentParserの属性・メソッド（Go版pyArgParserAttr相当）
pub fn argparse_attr(parser: &Rc<RefCell<ArgParserData>>, name: &str) -> Option<Value> {
    let parser = parser.clone();
    match name {
        "add_argument" => Some(py_bound_method(name, move |args, kwargs| {
            parser.borrow_mut().add_argument(args, kwargs, -1);
            Value::None
        })),
        "add_subparsers" => {
            Some(py_bound_method(name, move |_args, kwargs| {
                let mut action = ArgActionData::new(-1);
                action.is_subparsers = true;
                if let Some(v) = kw_get(kwargs, "dest") {
                    action.dest = v.as_str().unwrap_or_default().to_string();
                }
                if let Some(v) = kw_get(kwargs, "required") {
                    action.required = py_truthy(v);
                }
                let index = {
                    let mut parser = parser.borrow_mut();
                    parser.actions.push(action);
                    parser.actions.len() - 1
                };
                // 💡 Valueに専用variantが無いため目印付きObjで返す
                py_marker_obj(
                    "_SubParsersAction",
                    vec![
                        ("__subparsers_parser__", Value::ArgParser(parser.clone())),
                        ("__subparsers_action__", v_int(index as i64)),
                    ],
                )
            }))
        }
        "add_mutually_exclusive_group" => Some(py_bound_method(name, move |_args, _kwargs| {
            let index = {
                let mut parser = parser.borrow_mut();
                let index = parser.mutex_count;
                parser.mutex_count += 1;
                index
            };
            py_marker_obj(
                "_MutuallyExclusiveGroup",
                vec![
                    ("__mutex_parser__", Value::ArgParser(parser.clone())),
                    ("__mutex_index__", v_int(index)),
                ],
            )
        })),
        "parse_args" => Some(py_bound_method(name, move |args, _kwargs| {
            let argv: Vec<String> = if !args.is_empty() && !args[0].is_none() {
                py_iter_items(&args[0])
                    .iter()
                    .map(|item| item.as_str().unwrap_or_default().to_string())
                    .collect()
            } else {
                py_sys_argv()
                    .iter()
                    .skip(1)
                    .map(|item| item.as_str().unwrap_or_default().to_string())
                    .collect()
            };
            py_argparse_parse_args(&parser, &argv)
        })),
        "print_help" => Some(py_bound_method(name, move |_args, _kwargs| {
            py_write_stdout(&py_argparse_format_help(&parser));
            Value::None
        })),
        "format_help" => Some(py_bound_method(name, move |_args, _kwargs| {
            v_string(py_argparse_format_help(&parser))
        })),
        "print_usage" => Some(py_bound_method(name, move |_args, _kwargs| {
            py_write_stdout(&py_argparse_usage(&parser));
            Value::None
        })),
        "format_usage" => Some(py_bound_method(name, move |_args, _kwargs| {
            v_string(py_argparse_usage(&parser))
        })),
        "error" => Some(py_bound_method(name, move |args, _kwargs| {
            let message = if args.is_empty() {
                String::new()
            } else {
                args[0].as_str().unwrap_or_default().to_string()
            };
            py_argparse_error(&parser, &message)
        })),
        "exit" => Some(py_bound_method(name, move |args, _kwargs| {
            let status = if !args.is_empty() && !args[0].is_none() {
                py_to_int64(&args[0])
            } else {
                0
            };
            let message = if args.len() > 1 && !args[1].is_none() {
                args[1].as_str().unwrap_or_default().to_string()
            } else {
                String::new()
            };
            py_argparse_exit(&parser, status, &message)
        })),
        "prog" => Some(v_string(parser.borrow().prog.clone())),
        _ => None,
    }
}

// 💡 Namespaceの属性
pub fn namespace_attr(namespace: &Rc<RefCell<NamespaceData>>, name: &str) -> Option<Value> {
    namespace.borrow().attrs.get(name).cloned()
}

// 💡 目印付きObjを作る（subparsers・排他グループ用）
fn py_marker_obj(class_name: &str, fields: Vec<(&str, Value)>) -> Value {
    let class = Rc::new(ClassData {
        name: class_name.to_string(),
        bases: Vec::new(),
        methods: RefCell::new(HashMap::new()),
        class_vars: Rc::new(RefCell::new(HashMap::new())),
        dataclass_fields: RefCell::new(Vec::new()),
        frozen: std::cell::Cell::new(false),
        builtin: None,
    });
    let mut map = HashMap::new();
    for (key, value) in fields {
        map.insert(key.to_string(), value);
    }
    Value::Obj(Rc::new(RefCell::new(ObjData { class, fields: map })))
}

// 💡 add_subparsersの戻り値の属性（add_parser）
pub fn subparsers_attr(obj: &Rc<RefCell<ObjData>>, name: &str) -> Option<Value> {
    if name != "add_parser" {
        return None;
    }
    let (parser, index) = {
        let obj = obj.borrow();
        let parser = match obj.fields.get("__subparsers_parser__") {
            Some(Value::ArgParser(parser)) => parser.clone(),
            _ => return None,
        };
        let index = py_to_int64(obj.fields.get("__subparsers_action__")?) as usize;
        (parser, index)
    };
    Some(py_bound_method(name, move |args, kwargs| {
        let sub_name = args
            .first()
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string();
        let help = kw_get(kwargs, "help")
            .filter(|v| !v.is_none())
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string();
        let epilog = kw_get(kwargs, "epilog")
            .filter(|v| !v.is_none())
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string();
        let description = kw_get(kwargs, "description")
            .filter(|v| !v.is_none())
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string();
        let prog = parser.borrow().prog.clone();
        let mut sub_data =
            new_arg_parser_data(&format!("{} {}", prog, sub_name), &description, &epilog);
        // 💡 一覧表示にはhelpを使う（descriptionとは別）
        sub_data.help_text = help;
        let sub = Rc::new(RefCell::new(sub_data));
        {
            let mut parser = parser.borrow_mut();
            if let Some(action) = parser.actions.get_mut(index) {
                action.sub_parsers.insert(sub_name.clone(), sub.clone());
                action.sub_order.push(sub_name);
            }
        }
        Value::ArgParser(sub)
    }))
}

// 💡 排他グループの属性（add_argument）
pub fn mutex_group_attr(obj: &Rc<RefCell<ObjData>>, name: &str) -> Option<Value> {
    if name != "add_argument" {
        return None;
    }
    let (parser, index) = {
        let obj = obj.borrow();
        let parser = match obj.fields.get("__mutex_parser__") {
            Some(Value::ArgParser(parser)) => parser.clone(),
            _ => return None,
        };
        let index = py_to_int64(obj.fields.get("__mutex_index__")?);
        (parser, index)
    };
    Some(py_bound_method(name, move |args, kwargs| {
        parser.borrow_mut().add_argument(args, kwargs, index);
        Value::None
    }))
}

// 💡 Namespaceのrepr（argparse.Namespace形式）
pub fn namespace_repr(ns: &Rc<RefCell<NamespaceData>>) -> String {
    let data = ns.borrow();
    let parts: Vec<String> = data
        .order
        .iter()
        .map(|name| {
            format!(
                "{}={}",
                name,
                py_repr(data.attrs.get(name).unwrap_or(&Value::None))
            )
        })
        .collect();
    format!("Namespace({})", parts.join(", "))
}
