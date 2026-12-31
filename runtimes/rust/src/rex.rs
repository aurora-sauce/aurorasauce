// 📌 正規表現（Pythonのre相当、自前バックトラッキングエンジン）
// 💡 Go版はRE2へ変換し末尾先読みのみ後段確認だったが、Rust版は
// 先読み・後読み・後方参照も含めて直接解釈する。\d \w \s はUnicode意味。
use crate::*;
use std::collections::HashMap;
use std::rc::Rc;

pub const PY_RE_TEMPLATE: i64 = 1;
pub const PY_RE_IGNORE_CASE: i64 = 2;
pub const PY_RE_LOCALE: i64 = 4;
pub const PY_RE_MULTILINE: i64 = 8;
pub const PY_RE_DOT_ALL: i64 = 16;
pub const PY_RE_UNICODE: i64 = 32;
pub const PY_RE_VERBOSE: i64 = 64;
pub const PY_RE_DEBUG: i64 = 128;
pub const PY_RE_ASCII: i64 = 256;

#[derive(Clone, Debug)]
pub enum ReClassItem {
    Range(char, char),
    Digit(bool),
    Word(bool),
    Space(bool),
}
#[derive(Clone, Debug)]
pub enum ReNode {
    Empty,
    // 💡 文字、大文字小文字を区別しないか、ASCII範囲だけか
    Char(char, bool, bool),
    AnyChar(bool),
    Class {
        neg: bool,
        items: Vec<ReClassItem>,
        ignore_case: bool,
        ascii: bool,
    },
    StartText,
    EndText,
    StartLine(bool),
    EndLine(bool),
    WordBoundary(bool, bool),
    Group(Option<usize>, Box<ReNode>),
    Concat(Vec<ReNode>),
    Alt(Vec<ReNode>),
    Repeat {
        node: Box<ReNode>,
        min: usize,
        max: Option<usize>,
        greedy: bool,
        possessive: bool,
    },
    Lookahead(Box<ReNode>, bool),
    Lookbehind(Box<ReNode>, bool),
    // 💡 原子的グループ（(?>...)、中へ戻って試し直さない）
    Atomic(Box<ReNode>),
    // 💡 後方参照（番号、大小区別なし、ASCII範囲だけか）
    Backref(usize, bool, bool),
    Conditional(usize, Box<ReNode>, Option<Box<ReNode>>),
}
#[derive(Debug)]
pub struct PatternData {
    pub source: String,
    pub flags: i64,
    pub groups: usize,
    pub names: HashMap<String, usize>,
    pub ast: ReNode,
}
#[derive(Debug)]
pub struct MatchData {
    pub pattern: Rc<PatternData>,
    pub text: String,
    // 💡 バイト位置の組（グループ0..、未参加は-1）
    pub indexes: Vec<i64>,
    pub pos: i64,
    pub endpos: i64,
    // 💡 最後に閉じたキャプチャグループの番号（lastindex用）
    pub lastindex: Option<usize>,
}
thread_local! {
    // 💡 現在組み立て中/展開中のパターン（re.error.pattern用）
    static RE_CURRENT_PATTERN: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}
pub fn py_re_error_class() -> Rc<ClassData> {
    // 💡 re.error（PatternError）はException派生。登録側と同じ
    // 共有クラスを使い、except re.errorで捕捉できるようにする
    py_shared_exc_class("re.error", "error", "Exception")
}
pub fn py_re_error(msg: &str, pos: usize) -> ! {
    py_re_error_pos(msg, Some(pos))
}
pub fn py_re_error_pos(msg: &str, pos: Option<usize>) -> ! {
    let pattern = RE_CURRENT_PATTERN.with(|p| p.borrow().clone());
    let text = match pos {
        Some(pos) => format!("{} at position {}", msg, pos),
        None => msg.to_string(),
    };
    let value = py_new_exc(&py_re_error_class(), &[v_string(text)]);
    if let Value::Obj(obj) = &value {
        let mut data = obj.borrow_mut();
        data.fields.insert("msg".to_string(), v_str_owned(msg));
        data.fields.insert(
            "pos".to_string(),
            match pos {
                Some(pos) => v_int(pos as i64),
                None => Value::None,
            },
        );
        data.fields.insert(
            "pattern".to_string(),
            match &pattern {
                Some(pattern) => v_str_owned(pattern),
                None => Value::None,
            },
        );
    }
    py_raise_value(value)
}
#[derive(Clone, Copy)]
struct ReFlags {
    ignore_case: bool,
    multiline: bool,
    dotall: bool,
    verbose: bool,
    ascii: bool,
}
struct ReParser {
    chars: Vec<char>,
    pos: usize,
    groups: usize,
    names: HashMap<String, usize>,
    // 💡 現在開いているキャプチャグループ（開いたグループへの後方参照禁止用）
    open_groups: Vec<usize>,
}
impl ReParser {
    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }
    fn peek2(&self) -> Option<char> {
        self.chars.get(self.pos + 1).copied()
    }
    fn bump(&mut self) -> Option<char> {
        let c = self.peek();
        if c.is_some() {
            self.pos += 1;
        }
        c
    }
    fn parse_alt(&mut self, flags: ReFlags) -> ReNode {
        let mut alts = vec![self.parse_concat(flags)];
        while self.peek() == Some('|') {
            self.pos += 1;
            alts.push(self.parse_concat(flags));
        }
        if alts.len() == 1 {
            alts.pop().unwrap()
        } else {
            ReNode::Alt(alts)
        }
    }
    // 💡 verbose時の空白と#コメントを読み飛ばす
    fn skip_verbose(&mut self, flags: ReFlags) {
        if !flags.verbose {
            return;
        }
        loop {
            match self.peek() {
                Some('#') => {
                    while let Some(c) = self.peek() {
                        self.pos += 1;
                        if c == '\n' {
                            break;
                        }
                    }
                }
                Some(' ' | '\t' | '\n' | '\r' | '\u{000b}' | '\u{000c}') => {
                    self.pos += 1;
                }
                _ => break,
            }
        }
    }
    fn parse_concat(&mut self, flags: ReFlags) -> ReNode {
        let mut nodes = Vec::new();
        loop {
            self.skip_verbose(flags);
            match self.peek() {
                None | Some('|') | Some(')') => break,
                _ => {}
            }
            // 💡 (?flags)形式は先頭でだけ許される（先頭分は
            // py_re_compileが処理済み）。ここに来たらエラーにする
            if self.peek() == Some('(') && self.peek2() == Some('?') {
                self.check_flag_directive_error();
            }
            let (atom, repeatable) = self.parse_atom(flags);
            // 💡 verboseでは原子と繰り返し指定の間の空白も無視される
            self.skip_verbose(flags);
            let atom = self.parse_quantifier(atom, repeatable, flags);
            nodes.push(atom);
        }
        match nodes.len() {
            0 => ReNode::Empty,
            1 => nodes.pop().unwrap(),
            _ => ReNode::Concat(nodes),
        }
    }
    // 💡 (?flags) / (?flags-flags) 形式ならCPythonと同じエラーにする
    fn check_flag_directive_error(&self) {
        let mut j = self.pos + 2;
        let mut saw = false;
        let mut saw_dash = false;
        while j < self.chars.len() && "aiLmsux-".contains(self.chars[j]) {
            saw = true;
            if self.chars[j] == '-' {
                saw_dash = true;
            }
            j += 1;
        }
        if saw && self.chars.get(j) == Some(&')') {
            if saw_dash {
                py_re_error("missing :", j);
            } else {
                py_re_error("global flags not at the start of the expression", self.pos);
            }
        }
    }
    // 💡 {m,n}形式の繰り返し指定を読む。形式でなければNone（リテラル扱い）
    fn try_parse_brace_repeat(&mut self) -> Option<(usize, Option<usize>, usize)> {
        // 💡 現在位置は'{'。{,}や{}は繰り返し指定ではない
        let save = self.pos;
        let mut j = save + 1;
        let mut min_s = String::new();
        while j < self.chars.len() && self.chars[j].is_ascii_digit() {
            min_s.push(self.chars[j]);
            j += 1;
        }
        let mut max_s: Option<String> = None;
        if self.chars.get(j) == Some(&',') {
            j += 1;
            let mut s = String::new();
            while j < self.chars.len() && self.chars[j].is_ascii_digit() {
                s.push(self.chars[j]);
                j += 1;
            }
            max_s = Some(s);
        }
        if self.chars.get(j) != Some(&'}')
            || (min_s.is_empty() && max_s.as_deref().unwrap_or("").is_empty())
        {
            return None;
        }
        let parse_bound = |text: &str| -> usize {
            // 💡 CPythonは4294967295以上でOverflowError
            let mut value: u64 = 0;
            for c in text.chars() {
                value = value
                    .saturating_mul(10)
                    .saturating_add(c as u64 - '0' as u64);
                if value >= 4294967295 {
                    py_raise("OverflowError", "the repetition number is too large");
                }
            }
            value as usize
        };
        let min = if min_s.is_empty() {
            0
        } else {
            parse_bound(&min_s)
        };
        let max = match &max_s {
            None => Some(min),
            Some(s) if s.is_empty() => None,
            Some(s) => Some(parse_bound(s)),
        };
        if let Some(mx) = max {
            if min > mx {
                py_re_error("min repeat greater than max repeat", save + 1);
            }
        }
        Some((min, max, j + 1))
    }
    fn parse_quantifier(&mut self, atom: ReNode, repeatable: bool, flags: ReFlags) -> ReNode {
        let quantifier_pos = self.pos;
        let (min, max) = match self.peek() {
            Some('*') => {
                self.pos += 1;
                (0, None)
            }
            Some('+') => {
                self.pos += 1;
                (1, None)
            }
            Some('?') => {
                self.pos += 1;
                (0, Some(1))
            }
            Some('{') => match self.try_parse_brace_repeat() {
                Some((min, max, next)) => {
                    self.pos = next;
                    (min, max)
                }
                None => return atom,
            },
            _ => return atom,
        };
        if !repeatable {
            py_re_error("nothing to repeat", quantifier_pos);
        }
        let mut greedy = true;
        let mut possessive = false;
        match self.peek() {
            Some('?') => {
                greedy = false;
                self.pos += 1;
            }
            Some('+') => {
                possessive = true;
                self.pos += 1;
            }
            _ => {}
        }
        // 💡 繰り返しの直後の繰り返し指定はmultiple repeat
        self.skip_verbose(flags);
        match self.peek() {
            Some('*' | '+' | '?') => {
                py_re_error("multiple repeat", self.pos);
            }
            Some('{') if self.try_parse_brace_repeat().is_some() => {
                py_re_error("multiple repeat", self.pos);
            }
            _ => {}
        }
        ReNode::Repeat {
            node: Box::new(atom),
            min,
            max,
            greedy,
            possessive,
        }
    }
    // 💡 原子と、それに繰り返し指定を付けられるかどうかを返す
    fn parse_atom(&mut self, flags: ReFlags) -> (ReNode, bool) {
        let start = self.pos;
        match self.bump() {
            None => (ReNode::Empty, false),
            Some('.') => (ReNode::AnyChar(flags.dotall), true),
            Some('^') => (ReNode::StartLine(flags.multiline), false),
            Some('$') => (ReNode::EndLine(flags.multiline), false),
            Some('[') => (self.parse_class(flags, start), true),
            Some('(') => self.parse_group(flags, start),
            Some('\\') => {
                let node = self.parse_escape(flags, start);
                // 💡 \A \Z \b \B には繰り返し指定を付けられない
                let repeatable = !matches!(
                    node,
                    ReNode::StartText | ReNode::EndText | ReNode::WordBoundary(_, _)
                );
                (node, repeatable)
            }
            Some('*' | '+' | '?') => py_re_error("nothing to repeat", start),
            Some('{') => {
                // 💡 繰り返し指定の形をした{...}が単独で来たらエラー
                self.pos = start;
                if self.try_parse_brace_repeat().is_some() {
                    py_re_error("nothing to repeat", start);
                }
                self.pos = start + 1;
                (ReNode::Char('{', flags.ignore_case, flags.ascii), true)
            }
            Some(c) => (ReNode::Char(c, flags.ignore_case, flags.ascii), true),
        }
    }
    // 💡 グループ名が識別子として正しいか確かめる
    fn check_group_name(&self, name: &str, name_pos: usize) {
        if name.is_empty() {
            py_re_error("missing group name", name_pos);
        }
        let mut chars = name.chars();
        let first = chars.next().unwrap();
        let valid = (first == '_'
            || py_in_ranges(crate::unicode_data::PY_IDENTIFIER_START_RANGES, first))
            && chars.all(|c| py_in_ranges(crate::unicode_data::PY_IDENTIFIER_CONTINUE_RANGES, c));
        if !valid {
            py_re_error(&format!("bad character in group name '{}'", name), name_pos);
        }
    }
    fn parse_group(&mut self, flags: ReFlags, open_pos: usize) -> (ReNode, bool) {
        // 💡 '(' 消費済み、open_posはその位置
        if self.peek() == Some('?') {
            self.pos += 1;
            match self.peek() {
                Some(':') => {
                    self.pos += 1;
                    let inner = self.parse_alt(flags);
                    self.expect_close(open_pos);
                    return (inner, true);
                }
                Some('=') => {
                    self.pos += 1;
                    let inner = self.parse_alt(flags);
                    self.expect_close(open_pos);
                    return (ReNode::Lookahead(Box::new(inner), false), true);
                }
                Some('!') => {
                    self.pos += 1;
                    let inner = self.parse_alt(flags);
                    self.expect_close(open_pos);
                    return (ReNode::Lookahead(Box::new(inner), true), true);
                }
                Some('<') => {
                    // 💡 (?<=...) (?<!...) のみ。(?<name>...)はPythonには無い
                    match self.peek2() {
                        Some('=') => {
                            self.pos += 2;
                            let inner = self.parse_alt(flags);
                            self.expect_close(open_pos);
                            return (ReNode::Lookbehind(Box::new(inner), false), true);
                        }
                        Some('!') => {
                            self.pos += 2;
                            let inner = self.parse_alt(flags);
                            self.expect_close(open_pos);
                            return (ReNode::Lookbehind(Box::new(inner), true), true);
                        }
                        _ => {
                            let next = self.peek2().map(|c| c.to_string()).unwrap_or_default();
                            py_re_error(&format!("unknown extension ?<{}", next), open_pos + 1);
                        }
                    }
                }
                Some('P') => {
                    self.pos += 1;
                    match self.peek() {
                        Some('<') => {
                            self.pos += 1;
                            let name_pos = self.pos;
                            let name =
                                self.read_until('>', "missing >, unterminated name", name_pos);
                            self.check_group_name(&name, name_pos);
                            return (
                                self.capture_group(Some((name, name_pos)), flags, open_pos),
                                true,
                            );
                        }
                        Some('=') => {
                            self.pos += 1;
                            let name_pos = self.pos;
                            let name = self.read_until(
                                ')',
                                "missing ), unterminated subpattern",
                                open_pos,
                            );
                            let idx = match self.names.get(&name) {
                                Some(&idx) => idx,
                                None => {
                                    py_re_error(&format!("unknown group name '{}'", name), name_pos)
                                }
                            };
                            if self.open_groups.contains(&idx) {
                                py_re_error("cannot refer to an open group", open_pos);
                            }
                            return (ReNode::Backref(idx, flags.ignore_case, flags.ascii), true);
                        }
                        _ => py_re_error("unknown extension ?P", open_pos + 1),
                    }
                }
                Some('#') => {
                    // 💡 コメント（繰り返し指定は付けられない）
                    self.pos += 1;
                    loop {
                        match self.bump() {
                            Some(')') => break,
                            Some(_) => {}
                            None => py_re_error("missing ), unterminated comment", open_pos),
                        }
                    }
                    return (ReNode::Empty, false);
                }
                Some('>') => {
                    self.pos += 1;
                    let inner = self.parse_alt(flags);
                    self.expect_close(open_pos);
                    return (ReNode::Atomic(Box::new(inner)), true);
                }
                Some('(') => {
                    // 💡 条件分岐 (?(id)yes|no)
                    self.pos += 1;
                    let cond_pos = self.pos;
                    let cond = self.read_until(')', "missing ), unterminated subpattern", open_pos);
                    let idx: usize = if !cond.is_empty() && cond.chars().all(|c| c.is_ascii_digit())
                    {
                        let idx: usize = cond.parse().unwrap_or(usize::MAX);
                        if idx == 0 {
                            py_re_error("bad group number", cond_pos);
                        }
                        if idx > self.groups {
                            py_re_error(&format!("invalid group reference {}", idx), cond_pos);
                        }
                        idx
                    } else {
                        self.check_group_name(&cond, cond_pos);
                        match self.names.get(&cond) {
                            Some(&idx) => idx,
                            None => {
                                py_re_error(&format!("unknown group name '{}'", cond), cond_pos)
                            }
                        }
                    };
                    let yes = self.parse_concat(flags);
                    let no = if self.peek() == Some('|') {
                        self.pos += 1;
                        let no = self.parse_concat(flags);
                        if self.peek() == Some('|') {
                            py_re_error(
                                "conditional backref with more than two branches",
                                self.pos,
                            );
                        }
                        Some(Box::new(no))
                    } else {
                        None
                    };
                    self.expect_close(open_pos);
                    return (ReNode::Conditional(idx, Box::new(yes), no), true);
                }
                _ => {
                    // 💡 (?flags:...) 形式
                    let mut j = self.pos;
                    while j < self.chars.len() && "aiLmsux-".contains(self.chars[j]) {
                        j += 1;
                    }
                    if j > self.pos && self.chars.get(j) == Some(&':') {
                        let spec: String = self.chars[self.pos..j].iter().collect();
                        let inner_flags = apply_flag_spec(flags, &spec, j);
                        self.pos = j + 1;
                        let inner = self.parse_alt(inner_flags);
                        self.expect_close(open_pos);
                        return (inner, true);
                    }
                    if j > self.pos && self.chars.get(j) == Some(&')') {
                        // 💡 (?flags)形式はparse_concat側で処理済みのはず
                        self.pos = open_pos;
                        self.check_flag_directive_error();
                    }
                    let next = self.peek().map(|c| c.to_string()).unwrap_or_default();
                    py_re_error(&format!("unknown extension ?{}", next), open_pos + 1);
                }
            }
        }
        (self.capture_group(None, flags, open_pos), true)
    }
    fn capture_group(
        &mut self,
        name: Option<(String, usize)>,
        flags: ReFlags,
        open_pos: usize,
    ) -> ReNode {
        self.groups += 1;
        let idx = self.groups;
        if let Some((name, name_pos)) = name {
            if let Some(&was) = self.names.get(&name) {
                py_re_error(
                    &format!(
                        "redefinition of group name '{}' as group {}; was group {}",
                        name, idx, was
                    ),
                    name_pos,
                );
            }
            self.names.insert(name, idx);
        }
        self.open_groups.push(idx);
        let inner = self.parse_alt(flags);
        self.open_groups.pop();
        self.expect_close(open_pos);
        ReNode::Group(Some(idx), Box::new(inner))
    }
    fn expect_close(&mut self, open_pos: usize) {
        if self.peek() == Some(')') {
            self.pos += 1;
        } else {
            py_re_error("missing ), unterminated subpattern", open_pos);
        }
    }
    fn read_until(&mut self, end: char, error_msg: &str, error_pos: usize) -> String {
        let mut out = String::new();
        while let Some(c) = self.bump() {
            if c == end {
                return out;
            }
            out.push(c);
        }
        py_re_error(error_msg, error_pos)
    }
    fn parse_class(&mut self, flags: ReFlags, open_pos: usize) -> ReNode {
        // 💡 '[' 消費済み、open_posはその位置
        let mut neg = false;
        if self.peek() == Some('^') {
            neg = true;
            self.pos += 1;
        }
        let mut items: Vec<ReClassItem> = Vec::new();
        let mut first = true;
        loop {
            match self.peek() {
                None => py_re_error("unterminated character set", open_pos),
                Some(']') if !first => {
                    self.pos += 1;
                    break;
                }
                _ => {}
            }
            first = false;
            let lo_pos = self.pos;
            // 💡 クラス内エスケープ（\d等）。範囲の端にはできない
            if self.peek() == Some('\\') {
                if let Some((item, raw)) = self.try_class_escape() {
                    if self.peek() == Some('-') && self.peek2().map(|c| c != ']').unwrap_or(false) {
                        self.pos += 1;
                        let hi_raw = self.class_range_hi_raw(flags, open_pos);
                        py_re_error(&format!("bad character range {}-{}", raw, hi_raw), lo_pos);
                    }
                    items.push(item);
                    continue;
                }
            }
            let (lo, lo_raw) = self.parse_class_char(flags, open_pos);
            if self.peek() == Some('-') && self.peek2().map(|c| c != ']').unwrap_or(false) {
                self.pos += 1;
                if self.peek() == Some('\\') {
                    if let Some((_, hi_raw)) = self.try_class_escape() {
                        py_re_error(
                            &format!("bad character range {}-{}", lo_raw, hi_raw),
                            lo_pos,
                        );
                    }
                }
                let (hi, hi_raw) = self.parse_class_char(flags, open_pos);
                if lo > hi {
                    py_re_error(
                        &format!("bad character range {}-{}", lo_raw, hi_raw),
                        lo_pos,
                    );
                }
                items.push(ReClassItem::Range(lo, hi));
            } else {
                items.push(ReClassItem::Range(lo, lo));
            }
        }
        ReNode::Class {
            neg,
            items,
            ignore_case: flags.ignore_case,
            ascii: flags.ascii,
        }
    }
    // 💡 範囲の右端の原文だけを取り出す（エラー文面用）
    fn class_range_hi_raw(&mut self, flags: ReFlags, open_pos: usize) -> String {
        if self.peek() == Some('\\') {
            if let Some((_, raw)) = self.try_class_escape() {
                return raw;
            }
        }
        self.parse_class_char(flags, open_pos).1
    }
    fn try_class_escape(&mut self) -> Option<(ReClassItem, String)> {
        // 💡 \d \D \w \W \s \S のときだけ消費する
        let item = match self.peek2() {
            Some('d') => ReClassItem::Digit(false),
            Some('D') => ReClassItem::Digit(true),
            Some('w') => ReClassItem::Word(false),
            Some('W') => ReClassItem::Word(true),
            Some('s') => ReClassItem::Space(false),
            Some('S') => ReClassItem::Space(true),
            _ => return None,
        };
        let raw: String = self.chars[self.pos..self.pos + 2].iter().collect();
        self.pos += 2;
        Some((item, raw))
    }
    // 💡 クラス内の1文字と、その原文（エラー文面用）を返す
    fn parse_class_char(&mut self, flags: ReFlags, open_pos: usize) -> (char, String) {
        let start = self.pos;
        match self.bump() {
            Some('\\') => match self.parse_escape_char(flags, true, start) {
                EscapeResult::Char(c) => (c, self.chars[start..self.pos].iter().collect()),
                EscapeResult::Node(_) => py_re_error("bad escape", start),
            },
            Some(c) => (c, c.to_string()),
            None => py_re_error("unterminated character set", open_pos),
        }
    }
    fn parse_escape(&mut self, flags: ReFlags, start: usize) -> ReNode {
        match self.parse_escape_char(flags, false, start) {
            EscapeResult::Char(c) => ReNode::Char(c, flags.ignore_case, flags.ascii),
            EscapeResult::Node(n) => n,
        }
    }
    // 💡 startは'\\'の位置。エラー位置はCPythonに合わせる
    fn parse_escape_char(&mut self, flags: ReFlags, in_class: bool, start: usize) -> EscapeResult {
        let c = match self.bump() {
            Some(c) => c,
            None => py_re_error("bad escape (end of pattern)", start),
        };
        match c {
            'd' | 'D' | 'w' | 'W' | 's' | 'S' if !in_class => {
                let item = match c {
                    'd' | 'D' => ReClassItem::Digit(false),
                    'w' | 'W' => ReClassItem::Word(false),
                    _ => ReClassItem::Space(false),
                };
                EscapeResult::Node(ReNode::Class {
                    neg: c.is_ascii_uppercase(),
                    items: vec![item],
                    ignore_case: false,
                    ascii: flags.ascii,
                })
            }
            'A' if !in_class => EscapeResult::Node(ReNode::StartText),
            'Z' if !in_class => EscapeResult::Node(ReNode::EndText),
            'b' if !in_class => EscapeResult::Node(ReNode::WordBoundary(true, flags.ascii)),
            'B' if !in_class => EscapeResult::Node(ReNode::WordBoundary(false, flags.ascii)),
            'b' => EscapeResult::Char('\u{0008}'),
            'n' => EscapeResult::Char('\n'),
            'r' => EscapeResult::Char('\r'),
            't' => EscapeResult::Char('\t'),
            'f' => EscapeResult::Char('\u{000c}'),
            'v' => EscapeResult::Char('\u{000b}'),
            'a' => EscapeResult::Char('\u{0007}'),
            'x' => EscapeResult::Char(self.read_hex(2, 'x', start)),
            'u' => EscapeResult::Char(self.read_hex(4, 'u', start)),
            'U' => EscapeResult::Char(self.read_hex(8, 'U', start)),
            'N' => {
                // 💡 \N{名前}はUnicode名表を持たないため未対応。
                // 形式の誤りだけはCPythonと同じ文面で知らせる
                if self.peek() != Some('{') {
                    py_re_error("missing {", start + 2);
                }
                self.pos += 1;
                let name_pos = self.pos;
                let name = self.read_until('}', "missing }, unterminated name", name_pos);
                if name.is_empty() {
                    py_re_error("missing character name", name_pos);
                }
                py_re_error(&format!("undefined character name '{}'", name), start)
            }
            '0'..='9' => self.parse_digit_escape(c, flags, in_class, start),
            c if c.is_ascii_alphanumeric() => py_re_error(&format!("bad escape \\{}", c), start),
            c => EscapeResult::Char(c),
        }
    }
    // 💡 数字エスケープ: 8進数か後方参照かはCPythonの規則で決める
    fn parse_digit_escape(
        &mut self,
        first: char,
        flags: ReFlags,
        in_class: bool,
        start: usize,
    ) -> EscapeResult {
        let is_oct = |c: Option<char>| c.map(|c| ('0'..='7').contains(&c)).unwrap_or(false);
        // 💡 クラス内は常に8進数（\8 \9はbad escape）
        // 💡 クラス外でも3桁そろった8進数と\0始まりは8進数
        let three_octal = is_oct(Some(first)) && is_oct(self.peek()) && is_oct(self.peek2());
        if in_class || three_octal || first == '0' {
            if in_class && !is_oct(Some(first)) {
                py_re_error(&format!("bad escape \\{}", first), start);
            }
            let mut digits = vec![first];
            while digits.len() < 3 && is_oct(self.peek()) {
                digits.push(self.bump().unwrap());
            }
            let value = digits
                .iter()
                .fold(0u32, |acc, d| acc * 8 + (*d as u32 - '0' as u32));
            if value > 0o377 {
                let text: String = digits.iter().collect();
                py_re_error(
                    &format!("octal escape value \\{} outside of range 0-0o377", text),
                    start,
                );
            }
            return EscapeResult::Char(char::from_u32(value).unwrap_or('\u{FFFD}'));
        }
        // 💡 後方参照（1桁、または次の数字まで含めた2桁）
        let mut idx = first as usize - '0' as usize;
        if let Some(d) = self.peek().filter(|c| c.is_ascii_digit()) {
            idx = idx * 10 + (d as usize - '0' as usize);
            self.pos += 1;
        }
        if self.open_groups.contains(&idx) {
            py_re_error("cannot refer to an open group", start);
        }
        if idx > self.groups {
            py_re_error(&format!("invalid group reference {}", idx), start + 1);
        }
        EscapeResult::Node(ReNode::Backref(idx, flags.ignore_case, flags.ascii))
    }
    fn read_hex(&mut self, count: usize, kind: char, start: usize) -> char {
        let mut value = 0u32;
        let mut digits = String::new();
        for _ in 0..count {
            match self.peek().and_then(|c| c.to_digit(16)) {
                Some(d) => {
                    value = value * 16 + d;
                    digits.push(self.bump().unwrap());
                }
                None => py_re_error(&format!("incomplete escape \\{}{}", kind, digits), start),
            }
        }
        // 💡 サロゲートはRustのcharで表せないためエラーにする（差異として残る）
        char::from_u32(value)
            .unwrap_or_else(|| py_re_error(&format!("bad escape \\{}{}", kind, digits), start))
    }
}
enum EscapeResult {
    Char(char),
    Node(ReNode),
}
// 💡 (?flags-flags:...)の指定を適用する。end_posは':'または')'の位置
fn apply_flag_spec(mut flags: ReFlags, spec: &str, end_pos: usize) -> ReFlags {
    let (on, off) = match spec.split_once('-') {
        Some((on, off)) => (on, off),
        None => (spec, ""),
    };
    if on.contains('L') || off.contains('L') {
        // 💡 (?L:a)はLの直後、(?L)は')'の位置がエラー位置になる
        py_re_error(
            "bad inline flags: cannot use 'L' flag with a str pattern",
            end_pos,
        );
    }
    for c in on.chars() {
        if off.contains(c) {
            py_re_error("bad inline flags: flag turned on and off", end_pos);
        }
    }
    if on.chars().filter(|c| matches!(c, 'a' | 'u')).count() > 1
        && on.contains('a')
        && on.contains('u')
    {
        py_re_error(
            "bad inline flags: flags 'a', 'u' and 'L' are incompatible",
            end_pos - 1,
        );
    }
    if off.contains('a') || off.contains('u') {
        py_re_error(
            "bad inline flags: cannot turn off flags 'a', 'u' and 'L'",
            end_pos,
        );
    }
    for c in on.chars() {
        match c {
            'i' => flags.ignore_case = true,
            'm' => flags.multiline = true,
            's' => flags.dotall = true,
            'x' => flags.verbose = true,
            'a' => flags.ascii = true,
            'u' => flags.ascii = false,
            _ => {}
        }
    }
    for c in off.chars() {
        match c {
            'i' => flags.ignore_case = false,
            'm' => flags.multiline = false,
            's' => flags.dotall = false,
            'x' => flags.verbose = false,
            _ => {}
        }
    }
    flags
}
pub fn py_re_compile(pattern: &str, flags: i64) -> Rc<PatternData> {
    RE_CURRENT_PATTERN.with(|p| *p.borrow_mut() = Some(pattern.to_string()));
    if flags & PY_RE_LOCALE != 0 {
        py_raise("ValueError", "cannot use LOCALE flag with a str pattern");
    }
    let mut initial = ReFlags {
        ignore_case: flags & PY_RE_IGNORE_CASE != 0,
        multiline: flags & PY_RE_MULTILINE != 0,
        dotall: flags & PY_RE_DOT_ALL != 0,
        verbose: flags & PY_RE_VERBOSE != 0,
        ascii: flags & PY_RE_ASCII != 0,
    };
    let chars: Vec<char> = pattern.chars().collect();
    // 💡 先頭の全体フラグ指定 (?flags) とコメント (?#...) を処理する。
    // verbose時は空白・#コメントを挟んでも全体指定として扱われる
    let mut pos = 0usize;
    let mut inline_flags: i64 = 0;
    loop {
        if initial.verbose {
            loop {
                match chars.get(pos) {
                    Some('#') => {
                        while pos < chars.len() {
                            let c = chars[pos];
                            pos += 1;
                            if c == '\n' {
                                break;
                            }
                        }
                    }
                    Some(' ' | '\t' | '\n' | '\r' | '\u{000b}' | '\u{000c}') => {
                        pos += 1;
                    }
                    _ => break,
                }
            }
        }
        if chars.get(pos) == Some(&'(') && chars.get(pos + 1) == Some(&'#') {
            let open_pos = pos;
            pos += 2;
            loop {
                match chars.get(pos) {
                    Some(')') => {
                        pos += 1;
                        break;
                    }
                    Some(_) => pos += 1,
                    None => py_re_error("missing ), unterminated comment", open_pos),
                }
            }
            continue;
        }
        if chars.get(pos) == Some(&'(') && chars.get(pos + 1) == Some(&'?') {
            let mut j = pos + 2;
            while j < chars.len() && "aiLmsux".contains(chars[j]) {
                j += 1;
            }
            if j > pos + 2 && chars.get(j) == Some(&')') {
                let spec: String = chars[pos + 2..j].iter().collect();
                initial = apply_flag_spec(initial, &spec, j);
                for c in spec.chars() {
                    inline_flags |= match c {
                        'i' => PY_RE_IGNORE_CASE,
                        'm' => PY_RE_MULTILINE,
                        's' => PY_RE_DOT_ALL,
                        'x' => PY_RE_VERBOSE,
                        'a' => PY_RE_ASCII,
                        'u' => PY_RE_UNICODE,
                        _ => 0,
                    };
                }
                pos = j + 1;
                continue;
            }
        }
        break;
    }
    let mut parser = ReParser {
        chars,
        pos,
        groups: 0,
        names: HashMap::new(),
        open_groups: Vec::new(),
    };
    let ast = parser.parse_alt(initial);
    if parser.pos < parser.chars.len() {
        if parser.peek() == Some(')') {
            py_re_error("unbalanced parenthesis", parser.pos);
        }
        py_re_error("bad pattern", parser.pos);
    }
    // 💡 Pattern.flagsは全体指定を含み、ASCIIでなければUNICODEが立つ
    let mut result_flags = (flags | inline_flags) & !PY_RE_LOCALE;
    if initial.ascii {
        result_flags = (result_flags | PY_RE_ASCII) & !PY_RE_UNICODE;
    } else {
        result_flags = (result_flags & !PY_RE_ASCII) | PY_RE_UNICODE;
    }
    Rc::new(PatternData {
        source: pattern.to_string(),
        flags: result_flags,
        groups: parser.groups,
        names: parser.names,
        ast,
    })
}
// 📌 照合エンジン（継続渡しバックトラッキング）
// 💡 グループ番号ごとの開始・終了位置と、閉じた順序（lastindex用）
type Captures = Vec<Option<(usize, usize, u64)>>;
struct Matcher<'a> {
    text: &'a [char],
    steps: std::cell::Cell<u64>,
    close_seq: std::cell::Cell<u64>,
}
impl<'a> Matcher<'a> {
    fn is_word(&self, c: char, ascii: bool) -> bool {
        if ascii {
            c.is_ascii_alphanumeric() || c == '_'
        } else {
            // 💡 CPythonの\wは英数字（str.isalnum）とアンダースコアのみ。
            // 結合文字（Mn/Mc）やPcは含まれない
            py_is_alnum_rune(c) || c == '_'
        }
    }
    fn class_matches(&self, items: &[ReClassItem], c: char, ascii: bool) -> bool {
        items.iter().any(|item| match item {
            ReClassItem::Range(lo, hi) => *lo <= c && c <= *hi,
            ReClassItem::Digit(neg) => {
                let m = if ascii {
                    c.is_ascii_digit()
                } else {
                    py_is_decimal_rune(c)
                };
                m != *neg
            }
            ReClassItem::Word(neg) => self.is_word(c, ascii) != *neg,
            ReClassItem::Space(neg) => {
                let m = if ascii {
                    matches!(c, '\t' | '\n' | '\u{000b}' | '\u{000c}' | '\r' | ' ')
                } else {
                    py_is_space_rune(c)
                };
                m != *neg
            }
        })
    }
    // 💡 大文字小文字を区別しない照合で同一視される文字の集合。
    // CPythonのre.IGNORECASEはİ/ı/ſ/Kをi/I/s/S/k/Kと同一視する
    fn case_variants(&self, c: char, ascii: bool) -> Vec<char> {
        if ascii {
            if c.is_ascii_alphabetic() {
                return vec![c.to_ascii_lowercase(), c.to_ascii_uppercase()];
            }
            return vec![c];
        }
        let mut variants = vec![c];
        for group in [
            ['i', 'I', '\u{0130}', '\u{0131}'],
            ['s', 'S', '\u{017f}', 'S'],
            ['k', 'K', '\u{212a}', 'K'],
        ] {
            if group.contains(&c) {
                for g in group {
                    if !variants.contains(&g) {
                        variants.push(g);
                    }
                }
            }
        }
        // 💡 lower/upper/titleをたどる（σ/Σ/ςのような三つ組も拾う）
        for _ in 0..2 {
            let current = variants.clone();
            for v in current {
                for mapped in [py_char_lower(v), py_char_upper(v), py_char_title(v)] {
                    let mut chars = mapped.chars();
                    if let (Some(single), None) = (chars.next(), chars.next()) {
                        if !variants.contains(&single) {
                            variants.push(single);
                        }
                    }
                }
            }
        }
        variants
    }
    fn char_eq(&self, a: char, b: char, ignore_case: bool, ascii: bool) -> bool {
        if a == b {
            return true;
        }
        if !ignore_case {
            return false;
        }
        self.case_variants(a, ascii).contains(&b)
    }
    // 💡 1文字だけに一致する原子（繰り返しの高速経路用）
    fn atom_matches(&self, node: &ReNode, c: char) -> Option<bool> {
        match node {
            ReNode::Char(expected, ignore_case, ascii) => {
                Some(self.char_eq(c, *expected, *ignore_case, *ascii))
            }
            ReNode::AnyChar(dotall) => Some(*dotall || c != '\n'),
            ReNode::Class {
                neg,
                items,
                ignore_case,
                ascii,
            } => {
                let mut matched = self.class_matches(items, c, *ascii);
                if !matched && *ignore_case {
                    matched = self
                        .case_variants(c, *ascii)
                        .iter()
                        .any(|&v| self.class_matches(items, v, *ascii));
                }
                Some(matched != *neg)
            }
            _ => None,
        }
    }
    // 💡 継続はdyn FnMut（ジェネリクスだと再帰インスタンス化が終わらない）
    fn run(
        &self,
        node: &ReNode,
        pos: usize,
        caps: &mut Captures,
        cont: &mut dyn FnMut(&mut Captures, usize) -> bool,
    ) -> bool {
        self.steps.set(self.steps.get() + 1);
        if self.steps.get() > 10_000_000 {
            // 💡 破滅的バックトラッキングの打ち切り
            return false;
        }
        match node {
            ReNode::Empty => cont(caps, pos),
            ReNode::Char(c, ignore_case, ascii) => {
                pos < self.text.len()
                    && self.char_eq(self.text[pos], *c, *ignore_case, *ascii)
                    && cont(caps, pos + 1)
            }
            ReNode::AnyChar(dotall) => {
                pos < self.text.len() && (*dotall || self.text[pos] != '\n') && cont(caps, pos + 1)
            }
            ReNode::Class {
                neg,
                items,
                ignore_case,
                ascii,
            } => {
                if pos >= self.text.len() {
                    return false;
                }
                let c = self.text[pos];
                let mut matched = self.class_matches(items, c, *ascii);
                if !matched && *ignore_case {
                    matched = self
                        .case_variants(c, *ascii)
                        .iter()
                        .any(|&v| self.class_matches(items, v, *ascii));
                }
                (matched != *neg) && cont(caps, pos + 1)
            }
            ReNode::StartText => pos == 0 && cont(caps, pos),
            ReNode::EndText => pos == self.text.len() && cont(caps, pos),
            ReNode::StartLine(multiline) => {
                (pos == 0 || (*multiline && pos > 0 && self.text[pos - 1] == '\n'))
                    && cont(caps, pos)
            }
            ReNode::EndLine(multiline) => {
                let at_end = pos == self.text.len()
                    || (pos == self.text.len().saturating_sub(1) && self.text[pos] == '\n');
                let at_line_end = *multiline && pos < self.text.len() && self.text[pos] == '\n';
                (at_end || at_line_end) && cont(caps, pos)
            }
            ReNode::WordBoundary(want, ascii) => {
                let before = pos > 0 && self.is_word(self.text[pos - 1], *ascii);
                let after = pos < self.text.len() && self.is_word(self.text[pos], *ascii);
                ((before != after) == *want) && cont(caps, pos)
            }
            ReNode::Group(idx, inner) => match idx {
                None => self.run(inner, pos, caps, cont),
                Some(idx) => {
                    let saved = caps.get(*idx).copied().flatten();
                    let idx = *idx;
                    let close_seq = &self.close_seq;
                    let result = self.run(inner, pos, caps, &mut |caps, end| {
                        let prev = caps[idx];
                        close_seq.set(close_seq.get() + 1);
                        caps[idx] = Some((pos, end, close_seq.get()));
                        if cont(caps, end) {
                            true
                        } else {
                            caps[idx] = prev;
                            false
                        }
                    });
                    if !result && idx < caps.len() {
                        caps[idx] = saved;
                    }
                    result
                }
            },
            ReNode::Concat(nodes) => self.run_concat(nodes, 0, pos, caps, cont),
            ReNode::Alt(alts) => {
                for alt in alts {
                    let saved = caps.clone();
                    if self.run(alt, pos, caps, cont) {
                        return true;
                    }
                    *caps = saved;
                }
                false
            }
            ReNode::Repeat {
                node,
                min,
                max,
                greedy,
                possessive,
            } => {
                // 💡 1文字原子の繰り返しは再帰せず数えて試す
                // （長い文字列でもスタックを積まない）
                if self.atom_matches(node, 'a').is_some() {
                    return self.run_repeat_atom(
                        node,
                        *min,
                        *max,
                        *greedy,
                        *possessive,
                        pos,
                        caps,
                        cont,
                    );
                }
                if *possessive {
                    self.run_repeat_possessive(node, *min, *max, 0, pos, caps, cont)
                } else {
                    self.run_repeat(node, *min, *max, *greedy, 0, pos, caps, cont)
                }
            }
            ReNode::Atomic(inner) => {
                // 💡 最初に成功した一致だけを採用し、中へ戻らない
                let saved = caps.clone();
                let mut first: Option<Captures> = None;
                let mut first_end = pos;
                let matched = self.run(inner, pos, caps, &mut |caps, end| {
                    first = Some(caps.clone());
                    first_end = end;
                    true
                });
                if !matched {
                    *caps = saved;
                    return false;
                }
                *caps = first.unwrap();
                if cont(caps, first_end) {
                    true
                } else {
                    *caps = saved;
                    false
                }
            }
            ReNode::Lookahead(inner, neg) => {
                let saved = caps.clone();
                let matched = self.run(inner, pos, caps, &mut |_, _| true);
                if *neg {
                    *caps = saved;
                    !matched && cont(caps, pos)
                } else if matched {
                    // 💡 先読み内のキャプチャは残す（Python仕様）
                    if cont(caps, pos) {
                        true
                    } else {
                        *caps = saved;
                        false
                    }
                } else {
                    *caps = saved;
                    false
                }
            }
            ReNode::Lookbehind(inner, neg) => {
                let saved = caps.clone();
                let mut matched = false;
                for start in 0..=pos {
                    let mut trial = saved.clone();
                    if self.run(inner, start, &mut trial, &mut |_, end| end == pos) {
                        matched = true;
                        if !neg {
                            *caps = trial;
                        }
                        break;
                    }
                }
                if *neg {
                    *caps = saved;
                    !matched && cont(caps, pos)
                } else if matched {
                    if cont(caps, pos) {
                        true
                    } else {
                        *caps = saved;
                        false
                    }
                } else {
                    *caps = saved;
                    false
                }
            }
            ReNode::Backref(idx, ignore_case, ascii) => match caps.get(*idx).copied().flatten() {
                None => false,
                Some((start, end, _)) => {
                    let len = end - start;
                    if pos + len > self.text.len() {
                        return false;
                    }
                    let matched = (0..len).all(|i| {
                        self.char_eq(
                            self.text[pos + i],
                            self.text[start + i],
                            *ignore_case,
                            *ascii,
                        )
                    });
                    matched && cont(caps, pos + len)
                }
            },
            ReNode::Conditional(idx, yes, no) => {
                let participated = caps.get(*idx).copied().flatten().is_some();
                if participated {
                    self.run(yes, pos, caps, cont)
                } else if let Some(no) = no {
                    self.run(no, pos, caps, cont)
                } else {
                    cont(caps, pos)
                }
            }
        }
    }
    fn run_concat(
        &self,
        nodes: &[ReNode],
        index: usize,
        pos: usize,
        caps: &mut Captures,
        cont: &mut dyn FnMut(&mut Captures, usize) -> bool,
    ) -> bool {
        if index >= nodes.len() {
            return cont(caps, pos);
        }
        self.run(&nodes[index], pos, caps, &mut |caps, next| {
            self.run_concat(nodes, index + 1, next, caps, cont)
        })
    }
    #[allow(clippy::too_many_arguments)]
    fn run_repeat(
        &self,
        node: &ReNode,
        min: usize,
        max: Option<usize>,
        greedy: bool,
        count: usize,
        pos: usize,
        caps: &mut Captures,
        cont: &mut dyn FnMut(&mut Captures, usize) -> bool,
    ) -> bool {
        let can_more = max.map(|m| count < m).unwrap_or(true);
        if greedy {
            if can_more {
                let saved = caps.clone();
                let matched = self.run(node, pos, caps, &mut |caps, next| {
                    if next == pos {
                        // 💡 空一致は残りの最小回数を空のまま満たせる
                        // （(a?){2}が空文字列に一致するのと同じ）
                        cont(caps, next)
                    } else {
                        self.run_repeat(node, min, max, greedy, count + 1, next, caps, cont)
                    }
                });
                if matched {
                    return true;
                }
                *caps = saved;
            }
            count >= min && cont(caps, pos)
        } else {
            if count >= min {
                let saved = caps.clone();
                if cont(caps, pos) {
                    return true;
                }
                *caps = saved;
            }
            if can_more {
                return self.run(node, pos, caps, &mut |caps, next| {
                    if next == pos {
                        cont(caps, next)
                    } else {
                        self.run_repeat(node, min, max, greedy, count + 1, next, caps, cont)
                    }
                });
            }
            false
        }
    }
    // 💡 所有格の繰り返し: 各回は最初の成功だけを採用し、回数を
    // 減らして試し直すことはしない
    #[allow(clippy::too_many_arguments)]
    fn run_repeat_possessive(
        &self,
        node: &ReNode,
        min: usize,
        max: Option<usize>,
        count: usize,
        pos: usize,
        caps: &mut Captures,
        cont: &mut dyn FnMut(&mut Captures, usize) -> bool,
    ) -> bool {
        if max.map(|m| count >= m).unwrap_or(false) {
            return count >= min && cont(caps, pos);
        }
        let saved = caps.clone();
        let mut first: Option<Captures> = None;
        let mut first_end = pos;
        let matched = self.run(node, pos, caps, &mut |caps, end| {
            first = Some(caps.clone());
            first_end = end;
            true
        });
        if !matched {
            *caps = saved;
            return count >= min && cont(caps, pos);
        }
        *caps = first.unwrap();
        if first_end == pos {
            // 💡 空一致で止まる（最小回数は空で満たす）
            return cont(caps, pos);
        }
        self.run_repeat_possessive(node, min, max, count + 1, first_end, caps, cont)
    }
    // 💡 1文字原子の繰り返し: 一致する文字数を数えてから試す
    #[allow(clippy::too_many_arguments)]
    fn run_repeat_atom(
        &self,
        node: &ReNode,
        min: usize,
        max: Option<usize>,
        greedy: bool,
        possessive: bool,
        pos: usize,
        caps: &mut Captures,
        cont: &mut dyn FnMut(&mut Captures, usize) -> bool,
    ) -> bool {
        let limit = max.unwrap_or(usize::MAX);
        let mut avail = 0usize;
        while avail < limit
            && pos + avail < self.text.len()
            && self
                .atom_matches(node, self.text[pos + avail])
                .unwrap_or(false)
        {
            avail += 1;
        }
        self.steps.set(self.steps.get() + avail as u64);
        if avail < min {
            return false;
        }
        if possessive {
            return cont(caps, pos + avail);
        }
        let saved = caps.clone();
        if greedy {
            let mut take = avail;
            loop {
                if cont(caps, pos + take) {
                    return true;
                }
                *caps = saved.clone();
                if take == min {
                    break;
                }
                take -= 1;
            }
            false
        } else {
            let mut take = min;
            loop {
                if cont(caps, pos + take) {
                    return true;
                }
                *caps = saved.clone();
                if take == avail {
                    break;
                }
                take += 1;
            }
            false
        }
    }
}
fn char_to_byte(text: &str, char_pos: usize) -> usize {
    text.char_indices()
        .nth(char_pos)
        .map(|(i, _)| i)
        .unwrap_or(text.len())
}
fn byte_to_char(text: &str, byte_pos: usize) -> usize {
    text[..byte_pos.min(text.len())].chars().count()
}
fn make_match(
    pattern: &Rc<PatternData>,
    text: &str,
    caps: &Captures,
    start: usize,
    end: usize,
    pos: i64,
    endpos: i64,
) -> MatchData {
    let mut indexes = Vec::with_capacity((pattern.groups + 1) * 2);
    indexes.push(char_to_byte(text, start) as i64);
    indexes.push(char_to_byte(text, end) as i64);
    // 💡 lastindexは番号の大きさではなく最後に閉じたグループ
    let mut lastindex: Option<usize> = None;
    let mut last_seq = 0u64;
    for g in 1..=pattern.groups {
        match caps.get(g).copied().flatten() {
            Some((s, e, seq)) => {
                indexes.push(char_to_byte(text, s) as i64);
                indexes.push(char_to_byte(text, e) as i64);
                if seq > last_seq {
                    last_seq = seq;
                    lastindex = Some(g);
                }
            }
            None => {
                indexes.push(-1);
                indexes.push(-1);
            }
        }
    }
    MatchData {
        pattern: pattern.clone(),
        text: text.to_string(),
        indexes,
        pos,
        endpos,
        lastindex,
    }
}
fn try_match_at(
    pattern: &Rc<PatternData>,
    chars: &[char],
    start: usize,
    require_end: Option<usize>,
) -> Option<(Captures, usize)> {
    try_match_at_filtered(pattern, chars, start, require_end, false)
}
// 💡 reject_emptyはfinditerで空一致の次に同位置の空でない一致を探す用
fn try_match_at_filtered(
    pattern: &Rc<PatternData>,
    chars: &[char],
    start: usize,
    require_end: Option<usize>,
    reject_empty: bool,
) -> Option<(Captures, usize)> {
    let matcher = Matcher {
        text: chars,
        steps: std::cell::Cell::new(0),
        close_seq: std::cell::Cell::new(0),
    };
    let mut caps: Captures = vec![None; pattern.groups + 1];
    let mut end_found: Option<usize> = None;
    let matched = matcher.run(&pattern.ast, start, &mut caps, &mut |_, end| {
        if reject_empty && end == start {
            return false;
        }
        if let Some(required) = require_end {
            if end != required {
                return false;
            }
        }
        end_found = Some(end);
        true
    });
    if matched {
        Some((caps, end_found.unwrap_or(start)))
    } else {
        None
    }
}
pub fn py_re_search(
    p: &Rc<PatternData>,
    text: &str,
    pos: usize,
    endpos: usize,
) -> Option<MatchData> {
    let chars: Vec<char> = text.chars().collect();
    let endpos = endpos.min(chars.len());
    if pos > endpos {
        return None;
    }
    // 💡 endpos以降は見えないものとして切り取る（$の意味も合わせる）
    let slice = &chars[..endpos];
    for start in pos..=endpos {
        if let Some((caps, end)) = try_match_at(p, slice, start, None) {
            return Some(make_match(
                p,
                text,
                &caps,
                start,
                end,
                pos as i64,
                endpos as i64,
            ));
        }
    }
    None
}
pub fn py_re_match_at(
    p: &Rc<PatternData>,
    text: &str,
    pos: usize,
    endpos: usize,
) -> Option<MatchData> {
    let chars: Vec<char> = text.chars().collect();
    let endpos = endpos.min(chars.len());
    if pos > endpos {
        return None;
    }
    let slice = &chars[..endpos];
    let (caps, end) = try_match_at(p, slice, pos, None)?;
    Some(make_match(
        p,
        text,
        &caps,
        pos,
        end,
        pos as i64,
        endpos as i64,
    ))
}
pub fn py_re_full_match(
    p: &Rc<PatternData>,
    text: &str,
    pos: usize,
    endpos: usize,
) -> Option<MatchData> {
    let chars: Vec<char> = text.chars().collect();
    let endpos = endpos.min(chars.len());
    if pos > endpos {
        return None;
    }
    let slice = &chars[..endpos];
    let (caps, end) = try_match_at(p, slice, pos, Some(endpos))?;
    Some(make_match(
        p,
        text,
        &caps,
        pos,
        end,
        pos as i64,
        endpos as i64,
    ))
}
pub fn py_re_find_iter(
    p: &Rc<PatternData>,
    text: &str,
    pos: usize,
    endpos: usize,
) -> Vec<MatchData> {
    let chars: Vec<char> = text.chars().collect();
    let endpos = endpos.min(chars.len());
    let slice = &chars[..endpos];
    let mut out = Vec::new();
    let mut search_from = pos;
    // 💡 直前に空一致した位置。Python 3.7+では空でない一致の直後の
    // 同位置空一致は許され、空一致の直後は同位置の空でない一致を
    // 探し、それも無ければ1文字進む
    let mut empty_at: Option<usize> = None;
    while search_from <= endpos {
        let mut found: Option<(usize, Captures, usize)> = None;
        for start in search_from..=endpos {
            if empty_at == Some(start) {
                if let Some((caps, end)) = try_match_at_filtered(p, slice, start, None, true) {
                    found = Some((start, caps, end));
                    break;
                }
                continue;
            }
            if let Some((caps, end)) = try_match_at(p, slice, start, None) {
                found = Some((start, caps, end));
                break;
            }
        }
        let (start, caps, end) = match found {
            Some(f) => f,
            None => break,
        };
        out.push(make_match(
            p,
            text,
            &caps,
            start,
            end,
            pos as i64,
            endpos as i64,
        ));
        empty_at = if end == start { Some(end) } else { None };
        search_from = end;
    }
    out
}
// 💡 置換文字列の展開（\1 \g<name> \\）
pub fn py_re_expand(m: &MatchData, template: &str) -> String {
    RE_CURRENT_PATTERN.with(|p| *p.borrow_mut() = Some(m.pattern.source.clone()));
    let chars: Vec<char> = template.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] != '\\' {
            out.push(chars[i]);
            i += 1;
            continue;
        }
        if i + 1 >= chars.len() {
            py_re_error("bad escape (end of pattern)", i);
        }
        let next = chars[i + 1];
        match next {
            '\\' => {
                out.push('\\');
                i += 2;
            }
            'g' => {
                if chars.get(i + 2) != Some(&'<') {
                    py_re_error("missing < in \\g", i + 2);
                }
                let name_pos = i + 3;
                let mut end = name_pos;
                while end < chars.len() && chars[end] != '>' {
                    end += 1;
                }
                if end >= chars.len() {
                    py_re_error("missing >, unterminated name", name_pos);
                }
                let name: String = chars[name_pos..end].iter().collect();
                if name.is_empty() {
                    py_re_error("missing group name", name_pos);
                }
                if name.chars().all(|c| c.is_ascii_digit()) {
                    let n: usize = name.parse().unwrap_or(usize::MAX);
                    if n > m.pattern.groups {
                        py_raise("IndexError", &format!("unknown group name '{}'", name));
                    }
                    out.push_str(&match_group(m, n));
                } else {
                    // 💡 名前として正しくない形はre.error、正しいが
                    // 存在しない名前はIndexError
                    let mut name_chars = name.chars();
                    let first = name_chars.next().unwrap();
                    let valid = (first == '_'
                        || py_in_ranges(crate::unicode_data::PY_IDENTIFIER_START_RANGES, first))
                        && name_chars.all(|c| {
                            py_in_ranges(crate::unicode_data::PY_IDENTIFIER_CONTINUE_RANGES, c)
                        });
                    if !valid {
                        py_re_error(&format!("bad character in group name '{}'", name), name_pos);
                    }
                    match m.pattern.names.get(&name) {
                        Some(&n) => out.push_str(&match_group(m, n)),
                        None => py_raise("IndexError", &format!("unknown group name '{}'", name)),
                    }
                }
                i = end + 1;
            }
            '0'..='9' => {
                // 💡 パターン側と同じ規則: 3桁の8進数と\0始まりは
                // 8進数、それ以外はグループ参照
                let is_oct = |c: Option<&char>| c.map(|c| ('0'..='7').contains(c)).unwrap_or(false);
                let three_octal =
                    is_oct(Some(&next)) && is_oct(chars.get(i + 2)) && is_oct(chars.get(i + 3));
                if three_octal || next == '0' {
                    let mut value = 0u32;
                    let mut consumed = 0usize;
                    while consumed < 3 && is_oct(chars.get(i + 1 + consumed)) {
                        value = value * 8 + (chars[i + 1 + consumed] as u32 - '0' as u32);
                        consumed += 1;
                    }
                    if value > 0o377 {
                        let text: String = chars[i + 1..i + 1 + consumed].iter().collect();
                        py_re_error(
                            &format!("octal escape value \\{} outside of range 0-0o377", text),
                            i,
                        );
                    }
                    out.push(char::from_u32(value).unwrap_or('\u{FFFD}'));
                    i += 1 + consumed;
                } else {
                    let mut n = next as usize - '0' as usize;
                    let mut consumed = 1usize;
                    if let Some(d) = chars.get(i + 2).filter(|c| c.is_ascii_digit()) {
                        n = n * 10 + (*d as usize - '0' as usize);
                        consumed = 2;
                    }
                    if n > m.pattern.groups {
                        py_re_error(&format!("invalid group reference {}", n), i + 1);
                    }
                    out.push_str(&match_group(m, n));
                    i += 1 + consumed;
                }
            }
            'n' => {
                out.push('\n');
                i += 2;
            }
            'r' => {
                out.push('\r');
                i += 2;
            }
            't' => {
                out.push('\t');
                i += 2;
            }
            'a' => {
                out.push('\u{0007}');
                i += 2;
            }
            'f' => {
                out.push('\u{000c}');
                i += 2;
            }
            'v' => {
                out.push('\u{000b}');
                i += 2;
            }
            _ => py_re_error(&format!("bad escape \\{}", next), i),
        }
    }
    out
}
pub fn match_group(m: &MatchData, n: usize) -> String {
    match_group_or_none(m, n).unwrap_or_default()
}
pub fn match_group_or_none(m: &MatchData, n: usize) -> Option<String> {
    if n > m.pattern.groups {
        py_raise("IndexError", "no such group");
    }
    let start = m.indexes[n * 2];
    let end = m.indexes[n * 2 + 1];
    if start < 0 {
        return None;
    }
    Some(m.text[start as usize..end as usize].to_string())
}
pub fn match_group_by_name(m: &MatchData, name: &str) -> String {
    match m.pattern.names.get(name) {
        Some(&n) => match_group(m, n),
        None => py_raise("IndexError", "no such group"),
    }
}
pub fn py_re_escape(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        if "()[]{}?*+-|^$\\.&~# \t\n\r\u{000b}\u{000c}".contains(c) {
            out.push('\\');
        }
        out.push(c);
    }
    out
}
pub fn py_re_split(p: &Rc<PatternData>, text: &str, maxsplit: usize) -> Vec<Value> {
    let matches = py_re_find_iter(p, text, 0, text.chars().count());
    let mut out: Vec<Value> = Vec::new();
    let mut last = 0usize;
    for (done, m) in matches.iter().enumerate() {
        if maxsplit > 0 && done >= maxsplit {
            break;
        }
        out.push(v_str_owned(&text[last..m.indexes[0] as usize]));
        for g in 1..=p.groups {
            out.push(match match_group_or_none(m, g) {
                Some(s) => v_str_owned(&s),
                None => Value::None,
            });
        }
        last = m.indexes[1] as usize;
    }
    out.push(v_str_owned(&text[last..]));
    out
}
pub fn py_re_sub(p: &Rc<PatternData>, repl: &Value, text: &str, count: usize) -> (String, usize) {
    let matches = py_re_find_iter(p, text, 0, text.chars().count());
    let mut out = String::new();
    let mut last = 0usize;
    let mut done = 0;
    for m in matches {
        if count > 0 && done >= count {
            break;
        }
        out.push_str(&text[last..m.indexes[0] as usize]);
        let match_end = m.indexes[1] as usize;
        match repl {
            Value::Str(template) => out.push_str(&py_re_expand(&m, template)),
            _ => {
                let result = py_call(repl, &[Value::Match(Rc::new(m))], &Vec::new());
                match &result {
                    Value::Str(text) => out.push_str(text),
                    _ => py_raise(
                        "TypeError",
                        &format!(
                            "expected string or bytes-like object, got '{}'",
                            py_type_name(&result)
                        ),
                    ),
                }
            }
        }
        last = match_end;
        done += 1;
    }
    out.push_str(&text[last..]);
    (out, done)
}
// 📌 Pattern / Match属性
// 💡 パターン文字列（repr用）
pub fn pattern_source(p: &PatternData) -> String {
    p.source.clone()
}
pub fn pattern_attr(p: &Rc<PatternData>, name: &str) -> Option<Value> {
    let p2 = p.clone();
    type PatternMethod = Box<dyn Fn(&Rc<PatternData>, &[Value], &Kwargs) -> Value>;
    let method = |n: &'static str, f: PatternMethod| -> Value {
        let pp = p2.clone();
        v_func(
            n,
            Rc::new(move |args: &[Value], kw: &Kwargs| f(&pp, args, kw)),
        )
    };
    let text_pos = |args: &[Value]| -> (String, usize, usize) {
        let text = py_arg_str(&args[0]);
        let total = text.chars().count();
        let pos = args.get(1).map(py_to_i64_value).unwrap_or(0);
        let endpos = args.get(2).map(py_to_i64_value).unwrap_or(total as i64);
        // 💡 CPythonはpos/endposを0..lenへ丸める（負数は0）
        let pos = pos.clamp(0, total as i64) as usize;
        let endpos = endpos.clamp(0, total as i64) as usize;
        (text, pos, endpos)
    };
    Some(match name {
        "pattern" => v_str_owned(&p.source),
        "flags" => v_int(p.flags),
        "groups" => v_int(p.groups as i64),
        "groupindex" => {
            let dict = v_dict();
            let mut ordered: Vec<(&String, &usize)> = p.names.iter().collect();
            ordered.sort_by_key(|(_, idx)| **idx);
            for (k, v) in ordered {
                py_dict_set(&dict, &v_str_owned(k), &v_int(*v as i64));
            }
            dict
        }
        "search" => method(
            "search",
            Box::new(move |p, args, _kw| {
                let (text, pos, endpos) = text_pos(args);
                match py_re_search(p, &text, pos, endpos) {
                    Some(m) => Value::Match(Rc::new(m)),
                    None => Value::None,
                }
            }),
        ),
        "match" => method(
            "match",
            Box::new(move |p, args, _kw| {
                let (text, pos, endpos) = text_pos(args);
                match py_re_match_at(p, &text, pos, endpos) {
                    Some(m) => Value::Match(Rc::new(m)),
                    None => Value::None,
                }
            }),
        ),
        "fullmatch" => method(
            "fullmatch",
            Box::new(move |p, args, _kw| {
                let (text, pos, endpos) = text_pos(args);
                match py_re_full_match(p, &text, pos, endpos) {
                    Some(m) => Value::Match(Rc::new(m)),
                    None => Value::None,
                }
            }),
        ),
        "finditer" => method(
            "finditer",
            Box::new(move |p, args, _kw| {
                let (text, pos, endpos) = text_pos(args);
                v_list(
                    py_re_find_iter(p, &text, pos, endpos)
                        .into_iter()
                        .map(|m| Value::Match(Rc::new(m)))
                        .collect(),
                )
            }),
        ),
        "findall" => method(
            "findall",
            Box::new(move |p, args, _kw| {
                let (text, pos, endpos) = text_pos(args);
                let mut out = Vec::new();
                for m in py_re_find_iter(p, &text, pos, endpos) {
                    if p.groups == 0 {
                        out.push(v_str_owned(&match_group(&m, 0)));
                    } else if p.groups == 1 {
                        out.push(v_str_owned(&match_group(&m, 1)));
                    } else {
                        out.push(v_tuple(
                            (1..=p.groups)
                                .map(|g| v_str_owned(&match_group(&m, g)))
                                .collect(),
                        ));
                    }
                }
                v_list(out)
            }),
        ),
        "split" => method(
            "split",
            Box::new(|p, args, kw| {
                let text = py_arg_str(&args[0]);
                let maxsplit = kw_get(kw, "maxsplit")
                    .map(py_to_i64_value)
                    .or_else(|| args.get(1).map(py_to_i64_value))
                    .unwrap_or(0);
                // 💡 負のmaxsplitは分割しない（CPython仕様）
                if maxsplit < 0 {
                    return v_list(vec![v_str_owned(&text)]);
                }
                v_list(py_re_split(p, &text, maxsplit as usize))
            }),
        ),
        "sub" => method(
            "sub",
            Box::new(|p, args, kw| {
                let text = py_arg_str(&args[1]);
                let count = kw_get(kw, "count")
                    .map(py_to_i64_value)
                    .or_else(|| args.get(2).map(py_to_i64_value))
                    .unwrap_or(0);
                // 💡 負のcountは置換しない（CPython仕様）
                if count < 0 {
                    return v_str_owned(&text);
                }
                let (result, _) = py_re_sub(p, &args[0], &text, count as usize);
                v_str_owned(&result)
            }),
        ),
        "subn" => method(
            "subn",
            Box::new(|p, args, kw| {
                let text = py_arg_str(&args[1]);
                let count = kw_get(kw, "count")
                    .map(py_to_i64_value)
                    .or_else(|| args.get(2).map(py_to_i64_value))
                    .unwrap_or(0);
                if count < 0 {
                    return v_tuple(vec![v_str_owned(&text), v_int(0)]);
                }
                let (result, n) = py_re_sub(p, &args[0], &text, count as usize);
                v_tuple(vec![v_str_owned(&result), v_int(n as i64)])
            }),
        ),
        "scanner" => method(
            "scanner",
            Box::new(|p, _args, _kw| Value::Pattern(p.clone())),
        ),
        _ => return None,
    })
}
pub fn match_attr(m: &Rc<MatchData>, name: &str) -> Option<Value> {
    let m2 = m.clone();
    type MatchMethod = Box<dyn Fn(&MatchData, &[Value], &Kwargs) -> Value>;
    let method = |n: &'static str, f: MatchMethod| -> Value {
        let mm = m2.clone();
        v_func(
            n,
            Rc::new(move |args: &[Value], kw: &Kwargs| f(&mm, args, kw)),
        )
    };
    let group_index = |m: &MatchData, v: &Value| -> usize {
        match v {
            Value::Str(s) => *m
                .pattern
                .names
                .get(&**s)
                .unwrap_or_else(|| py_raise("IndexError", "no such group")),
            _ => {
                let n = py_to_i64_value(v);
                if n < 0 || n as usize > m.pattern.groups {
                    py_raise("IndexError", "no such group");
                }
                n as usize
            }
        }
    };
    Some(match name {
        "re" => Value::Pattern(m.pattern.clone()),
        "string" => v_str_owned(&m.text),
        "pos" => v_int(m.pos),
        "endpos" => v_int(m.endpos),
        "lastindex" => match m.lastindex {
            Some(g) => v_int(g as i64),
            None => Value::None,
        },
        "lastgroup" => {
            // 💡 最後に閉じたグループが名前付きのときだけその名前
            let found = m.lastindex.and_then(|g| {
                m.pattern
                    .names
                    .iter()
                    .find(|(_, idx)| **idx == g)
                    .map(|(n, _)| n.clone())
            });
            match found {
                Some(n) => v_str_owned(&n),
                None => Value::None,
            }
        }
        "group" => method(
            "group",
            Box::new(move |m, args, _kw| {
                if args.is_empty() {
                    return v_str_owned(&match_group(m, 0));
                }
                if args.len() == 1 {
                    return match match_group_or_none(m, group_index(m, &args[0])) {
                        Some(s) => v_str_owned(&s),
                        None => Value::None,
                    };
                }
                v_tuple(
                    args.iter()
                        .map(|a| match match_group_or_none(m, group_index(m, a)) {
                            Some(s) => v_str_owned(&s),
                            None => Value::None,
                        })
                        .collect(),
                )
            }),
        ),
        "groups" => method(
            "groups",
            Box::new(|m, args, _kw| {
                let default = args.first().cloned().unwrap_or(Value::None);
                v_tuple(
                    (1..=m.pattern.groups)
                        .map(|g| match match_group_or_none(m, g) {
                            Some(s) => v_str_owned(&s),
                            None => default.clone(),
                        })
                        .collect(),
                )
            }),
        ),
        "groupdict" => method(
            "groupdict",
            Box::new(|m, args, _kw| {
                let default = args.first().cloned().unwrap_or(Value::None);
                let dict = v_dict();
                let mut ordered: Vec<(&String, &usize)> = m.pattern.names.iter().collect();
                ordered.sort_by_key(|(_, idx)| **idx);
                for (name, idx) in ordered {
                    let value = match match_group_or_none(m, *idx) {
                        Some(s) => v_str_owned(&s),
                        None => default.clone(),
                    };
                    py_dict_set(&dict, &v_str_owned(name), &value);
                }
                dict
            }),
        ),
        "start" => method(
            "start",
            Box::new(move |m, args, _kw| {
                let g = args.first().map(|a| group_index(m, a)).unwrap_or(0);
                let start = m.indexes[g * 2];
                if start < 0 {
                    v_int(-1)
                } else {
                    v_int(byte_to_char(&m.text, start as usize) as i64)
                }
            }),
        ),
        "end" => method(
            "end",
            Box::new(move |m, args, _kw| {
                let g = args.first().map(|a| group_index(m, a)).unwrap_or(0);
                let end = m.indexes[g * 2 + 1];
                if end < 0 {
                    v_int(-1)
                } else {
                    v_int(byte_to_char(&m.text, end as usize) as i64)
                }
            }),
        ),
        "span" => method(
            "span",
            Box::new(move |m, args, _kw| {
                let g = args.first().map(|a| group_index(m, a)).unwrap_or(0);
                let start = m.indexes[g * 2];
                let end = m.indexes[g * 2 + 1];
                if start < 0 {
                    v_tuple(vec![v_int(-1), v_int(-1)])
                } else {
                    v_tuple(vec![
                        v_int(byte_to_char(&m.text, start as usize) as i64),
                        v_int(byte_to_char(&m.text, end as usize) as i64),
                    ])
                }
            }),
        ),
        "expand" => method(
            "expand",
            Box::new(|m, args, _kw| v_str_owned(&py_re_expand(m, &py_arg_str(&args[0])))),
        ),
        _ => return None,
    })
}
pub fn match_repr(m: &MatchData) -> String {
    let start = byte_to_char(&m.text, m.indexes[0] as usize);
    let end = byte_to_char(&m.text, m.indexes[1] as usize);
    format!(
        "<re.Match object; span=({}, {}), match={}>",
        start,
        end,
        py_str_repr(&match_group(m, 0))
    )
}
pub fn pattern_repr(p: &PatternData) -> String {
    // 💡 フラグはre.XXXの組み合わせで表示する
    let mut names: Vec<&str> = Vec::new();
    if p.flags & PY_RE_IGNORE_CASE != 0 {
        names.push("re.IGNORECASE");
    }
    if p.flags & PY_RE_MULTILINE != 0 {
        names.push("re.MULTILINE");
    }
    if p.flags & PY_RE_DOT_ALL != 0 {
        names.push("re.DOTALL");
    }
    if p.flags & PY_RE_VERBOSE != 0 {
        names.push("re.VERBOSE");
    }
    if p.flags & PY_RE_ASCII != 0 {
        names.push("re.ASCII");
    }
    if names.is_empty() {
        format!("re.compile({})", py_str_repr(&p.source))
    } else {
        format!(
            "re.compile({}, {})",
            py_str_repr(&p.source),
            names.join("|")
        )
    }
}
// 📌 reモジュール登録
pub fn py_register_re_module(attrs: &mut HashMap<String, Value>) {
    attrs.insert("IGNORECASE".into(), v_int(PY_RE_IGNORE_CASE));
    attrs.insert("I".into(), v_int(PY_RE_IGNORE_CASE));
    attrs.insert("MULTILINE".into(), v_int(PY_RE_MULTILINE));
    attrs.insert("M".into(), v_int(PY_RE_MULTILINE));
    attrs.insert("DOTALL".into(), v_int(PY_RE_DOT_ALL));
    attrs.insert("S".into(), v_int(PY_RE_DOT_ALL));
    attrs.insert("VERBOSE".into(), v_int(PY_RE_VERBOSE));
    attrs.insert("X".into(), v_int(PY_RE_VERBOSE));
    attrs.insert("ASCII".into(), v_int(PY_RE_ASCII));
    attrs.insert("A".into(), v_int(PY_RE_ASCII));
    attrs.insert("UNICODE".into(), v_int(PY_RE_UNICODE));
    attrs.insert("U".into(), v_int(PY_RE_UNICODE));
    attrs.insert("LOCALE".into(), v_int(PY_RE_LOCALE));
    attrs.insert("L".into(), v_int(PY_RE_LOCALE));
    attrs.insert("TEMPLATE".into(), v_int(PY_RE_TEMPLATE));
    attrs.insert("T".into(), v_int(PY_RE_TEMPLATE));
    attrs.insert("DEBUG".into(), v_int(PY_RE_DEBUG));
    attrs.insert("Pattern".into(), Value::Type(Rc::from("Pattern")));
    attrs.insert("Match".into(), Value::Type(Rc::from("Match")));
    attrs.insert("error".into(), Value::Class(py_re_error_class()));
    attrs.insert("PatternError".into(), Value::Class(py_re_error_class()));
    attrs.insert(
        "purge".into(),
        v_func(
            "purge",
            Rc::new(|_args: &[Value], _kw: &Kwargs| {
                // 💡 キャッシュを持たないため何もしない
                Value::None
            }),
        ),
    );
    attrs.insert(
        "compile".into(),
        v_func(
            "compile",
            Rc::new(|args: &[Value], kw: &Kwargs| {
                // 💡 Patternをそのまま受けた場合はflags指定時のみ再コンパイル
                if let Value::Pattern(p) = &args[0] {
                    let flags = kw_get(kw, "flags")
                        .map(py_to_i64_value)
                        .or_else(|| args.get(1).map(py_to_i64_value));
                    return match flags {
                        Some(f) if f != 0 => Value::Pattern(py_re_compile(&p.source, f)),
                        _ => Value::Pattern(p.clone()),
                    };
                }
                let pattern = py_arg_str(&args[0]);
                let flags = kw_get(kw, "flags")
                    .map(py_to_i64_value)
                    .or_else(|| args.get(1).map(py_to_i64_value))
                    .unwrap_or(0);
                Value::Pattern(py_re_compile(&pattern, flags))
            }),
        ),
    );
    attrs.insert(
        "escape".into(),
        v_func(
            "escape",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                v_str_owned(&py_re_escape(&py_arg_str(&args[0])))
            }),
        ),
    );
    for name in [
        "search",
        "match",
        "fullmatch",
        "finditer",
        "findall",
        "split",
        "sub",
        "subn",
    ] {
        attrs.insert(
            name.into(),
            v_func(
                name,
                Rc::new(move |args: &[Value], kw: &Kwargs| {
                    let (flags, rest): (i64, Vec<Value>) = match name {
                        "sub" | "subn" => {
                            let flags = kw_get(kw, "flags")
                                .map(py_to_i64_value)
                                .or_else(|| args.get(4).map(py_to_i64_value))
                                .unwrap_or(0);
                            let mut rest: Vec<Value> = args[1..].iter().take(3).cloned().collect();
                            if let Some(count) = kw_get(kw, "count") {
                                if rest.len() < 3 {
                                    rest.push(count.clone());
                                }
                            }
                            (flags, rest)
                        }
                        "split" => {
                            let flags = kw_get(kw, "flags")
                                .map(py_to_i64_value)
                                .or_else(|| args.get(3).map(py_to_i64_value))
                                .unwrap_or(0);
                            let mut rest: Vec<Value> = args[1..].iter().take(2).cloned().collect();
                            if let Some(maxsplit) = kw_get(kw, "maxsplit") {
                                if rest.len() < 2 {
                                    rest.push(maxsplit.clone());
                                }
                            }
                            (flags, rest)
                        }
                        _ => {
                            let flags = kw_get(kw, "flags")
                                .map(py_to_i64_value)
                                .or_else(|| args.get(2).map(py_to_i64_value))
                                .unwrap_or(0);
                            (flags, vec![args[1].clone()])
                        }
                    };
                    let compiled = match &args[0] {
                        Value::Pattern(p) => p.clone(),
                        v => py_re_compile(&py_arg_str(v), flags),
                    };
                    let method = pattern_attr(&compiled, name)
                        .unwrap_or_else(|| py_raise("AttributeError", name));
                    py_call(&method, &rest, &Vec::new())
                }),
            ),
        );
    }
}
