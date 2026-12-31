// 📌 pathlib.Path / os 相当（POSIX中心、Windowsは区切りとドライブ対応）
use crate::*;
use std::cell::RefCell;
use std::collections::HashMap;
use std::io::{Read, Seek, SeekFrom, Write};
use std::rc::Rc;

pub fn py_is_windows() -> bool {
    cfg!(windows)
}
pub fn py_path_sep() -> &'static str {
    if cfg!(windows) {
        "\\"
    } else {
        "/"
    }
}

// 💡 Path生成時の正規化（空は.、重複区切りと.要素の除去）
pub fn py_new_path(s: &str) -> String {
    if s.is_empty() {
        return ".".to_string();
    }
    let s = if cfg!(windows) {
        s.replace('/', "\\")
    } else {
        s.to_string()
    };
    let (drive, root, parts) = py_split_path(&s);
    let kept: Vec<String> = parts
        .into_iter()
        .filter(|p| p != "." && !p.is_empty())
        .collect();
    py_join_path_parts(&drive, &root, &kept)
}
// 💡 パスをドライブ・ルート・要素へ分ける
pub fn py_split_path(s: &str) -> (String, String, Vec<String>) {
    let sep = py_path_sep();
    let mut rest = s.to_string();
    let mut drive = String::new();
    let mut root = String::new();
    if cfg!(windows) {
        rest = rest.replace('/', "\\");
        let bytes = rest.as_bytes();
        if rest.len() >= 2 && bytes[1] == b':' && bytes[0].is_ascii_alphabetic() {
            drive = rest[..2].to_string();
            rest = rest[2..].to_string();
        } else if let Some(unc) = rest.strip_prefix("\\\\") {
            let segs: Vec<&str> = unc.split('\\').collect();
            if segs.len() >= 2 {
                drive = format!("\\\\{}\\{}", segs[0], segs[1]);
                root = "\\".to_string();
                rest = segs[2..].join("\\");
                if rest.is_empty() {
                    return (drive, root, Vec::new());
                }
                return (
                    drive,
                    root,
                    rest.split('\\')
                        .filter(|p| !p.is_empty())
                        .map(|p| p.to_string())
                        .collect(),
                );
            }
        }
    }
    if rest.starts_with(sep) {
        root = sep.to_string();
        if !cfg!(windows) && rest.starts_with("//") && !rest.starts_with("///") {
            root = "//".to_string();
        }
        rest = rest.trim_start_matches(sep).to_string();
    }
    if rest.is_empty() {
        return (drive, root, Vec::new());
    }
    let parts = rest
        .split(sep)
        .filter(|p| !p.is_empty())
        .map(|p| p.to_string())
        .collect();
    (drive, root, parts)
}
pub fn py_join_path_parts(drive: &str, root: &str, parts: &[String]) -> String {
    if parts.is_empty() {
        if !drive.is_empty() || !root.is_empty() {
            return format!("{}{}", drive, root);
        }
        return ".".to_string();
    }
    format!("{}{}{}", drive, root, parts.join(py_path_sep()))
}
pub fn py_path_parts(s: &str) -> Vec<String> {
    let (drive, root, parts) = py_split_path(s);
    let mut out = Vec::new();
    if !drive.is_empty() || !root.is_empty() {
        out.push(format!("{}{}", drive, root));
    }
    out.extend(parts);
    out
}
pub fn py_path_name(s: &str) -> String {
    let (_, _, parts) = py_split_path(s);
    parts.last().cloned().unwrap_or_default()
}
pub fn py_path_parent(s: &str) -> String {
    let (drive, root, mut parts) = py_split_path(s);
    if parts.is_empty() {
        return s.to_string();
    }
    parts.pop();
    py_join_path_parts(&drive, &root, &parts)
}
pub fn py_path_suffix(s: &str) -> String {
    let name = py_path_name(s);
    match name.rfind('.') {
        Some(idx) if idx > 0 => name[idx..].to_string(),
        _ => String::new(),
    }
}
pub fn py_path_suffixes(s: &str) -> Vec<String> {
    let name = py_path_name(s);
    let lead = name.len() - name.trim_start_matches('.').len();
    let mut out = Vec::new();
    let mut rest = &name[lead..];
    loop {
        match rest.find('.') {
            None => break,
            Some(idx) => {
                rest = &rest[idx..];
                match rest[1..].find('.') {
                    None => {
                        out.push(rest.to_string());
                        break;
                    }
                    Some(next) => {
                        out.push(rest[..next + 1].to_string());
                        rest = &rest[next + 1..];
                    }
                }
            }
        }
    }
    out
}
pub fn py_path_stem(s: &str) -> String {
    let name = py_path_name(s);
    let suffix = py_path_suffix(s);
    name[..name.len() - suffix.len()].to_string()
}
pub fn py_path_anchor(s: &str) -> String {
    let (drive, root, _) = py_split_path(s);
    format!("{}{}", drive, root)
}
pub fn py_path_drive(s: &str) -> String {
    py_split_path(s).0
}
pub fn py_path_root(s: &str) -> String {
    py_split_path(s).1
}
pub fn py_path_is_absolute(s: &str) -> bool {
    let (drive, root, _) = py_split_path(s);
    if cfg!(windows) {
        !drive.is_empty() && !root.is_empty()
    } else {
        !root.is_empty()
    }
}
pub fn py_path_join_str(p: &str, other: &str) -> String {
    let other_path = py_new_path(other);
    if py_path_is_absolute(&other_path) {
        return other_path;
    }
    if cfg!(windows)
        && !py_path_drive(&other_path).is_empty()
        && py_path_drive(&other_path) != py_path_drive(p)
    {
        return other_path;
    }
    if p == "." {
        return other_path;
    }
    if p.ends_with(py_path_sep()) {
        py_new_path(&format!("{}{}", p, other))
    } else {
        py_new_path(&format!("{}{}{}", p, py_path_sep(), other))
    }
}
pub fn py_path_with_name(s: &str, name: &str) -> String {
    if name.is_empty() || name.contains(py_path_sep()) {
        py_raise("ValueError", &format!("Invalid name '{}'", name));
    }
    if py_path_name(s).is_empty() {
        py_raise("ValueError", &format!("Path '{}' has an empty name", s));
    }
    let parent = py_path_parent(s);
    if parent == "." && !s.contains(py_path_sep()) {
        return name.to_string();
    }
    py_path_join_str(&parent, name)
}
pub fn py_path_with_suffix(s: &str, suffix: &str) -> String {
    if !suffix.is_empty() && !suffix.starts_with('.') {
        py_raise("ValueError", &format!("Invalid suffix '{}'", suffix));
    }
    if suffix.contains(py_path_sep()) {
        py_raise("ValueError", &format!("Invalid suffix '{}'", suffix));
    }
    if py_path_name(s).is_empty() {
        py_raise("ValueError", &format!("Path '{}' has an empty name", s));
    }
    py_path_with_name(s, &format!("{}{}", py_path_stem(s), suffix))
}
pub fn py_path_relative_to(s: &str, other: &str) -> String {
    let parts = py_path_parts(s);
    let other_parts = py_path_parts(other);
    if parts.len() < other_parts.len() || parts[..other_parts.len()] != other_parts[..] {
        py_raise(
            "ValueError",
            &format!("'{}' is not in the subpath of '{}'", s, other),
        );
    }
    let rest = &parts[other_parts.len()..];
    if rest.is_empty() {
        ".".to_string()
    } else {
        rest.join(py_path_sep())
    }
}
pub fn py_path_resolve(s: &str) -> String {
    if let Ok(abs) = std::fs::canonicalize(s) {
        return abs.to_string_lossy().to_string();
    }
    let abs = py_abs_path(s);
    // 💡 存在する祖先まではシンボリックリンクを解決する
    let mut rest = String::new();
    let mut cur = abs.clone();
    loop {
        if let Ok(resolved) = std::fs::canonicalize(&cur) {
            return format!("{}{}", resolved.to_string_lossy(), rest);
        }
        let parent = py_path_parent(&cur);
        if parent == cur {
            return abs;
        }
        rest = format!("{}{}{}", py_path_sep(), py_path_name(&cur), rest);
        cur = parent;
    }
}
pub fn py_to_path_str(v: &Value) -> String {
    match v {
        Value::Path(p) => p.to_string(),
        Value::Str(s) => py_new_path(s),
        _ => py_raise(
            "TypeError",
            &format!("expected str or Path, not {}", py_type_name(v)),
        ),
    }
}
// 📌 OSErrorの生成
pub fn py_errno_message(errno: i32) -> String {
    let msg = match errno {
        1 => "Operation not permitted",
        2 => "No such file or directory",
        5 => "Input/output error",
        13 => "Permission denied",
        17 => "File exists",
        20 => "Not a directory",
        21 => "Is a directory",
        22 => "Invalid argument",
        24 => "Too many open files",
        28 => "No space left on device",
        30 => "Read-only file system",
        32 => "Broken pipe",
        36 => "File name too long",
        39 => "Directory not empty",
        40 => "Too many levels of symbolic links",
        _ => return format!("Unknown error {}", errno),
    };
    msg.to_string()
}
pub fn py_raise_os_error(err: &std::io::Error, path: &str) -> ! {
    // 💡 Windowsではraw_os_errorがerrnoではなくWin32エラーコードで、
    // 💡 Python版の表示も「[WinError N] メッセージ: 'パス'」形式になる
    #[cfg(windows)]
    {
        if let Some(winerror) = err.raw_os_error() {
            let class = match winerror {
                // 💡 ERROR_FILE_NOT_FOUND / ERROR_PATH_NOT_FOUND
                2 | 3 => "FileNotFoundError",
                // 💡 ERROR_ACCESS_DENIED / ERROR_PRIVILEGE_NOT_HELD
                5 | 1314 => "PermissionError",
                // 💡 ERROR_FILE_EXISTS / ERROR_ALREADY_EXISTS
                80 | 183 => "FileExistsError",
                // 💡 ERROR_DIRECTORY
                267 => "NotADirectoryError",
                // 💡 ERROR_BROKEN_PIPE
                109 => "BrokenPipeError",
                _ => "OSError",
            };
            // 💡 RustのDisplay末尾「 (os error N)」と文末のピリオドを落として
            // 💡 Python版のメッセージ（FormatMessage由来）に寄せる
            let raw = err.to_string();
            let msg = raw
                .split(" (os error ")
                .next()
                .unwrap_or(&raw)
                .trim_end_matches('.');
            if path.is_empty() {
                py_raise(class, &format!("[WinError {}] {}", winerror, msg));
            } else {
                py_raise(
                    class,
                    &format!("[WinError {}] {}: {}", winerror, msg, py_str_repr(path)),
                );
            }
        }
    }
    let errno = err.raw_os_error().unwrap_or(5);
    let class = match errno {
        2 => "FileNotFoundError",
        13 | 1 => "PermissionError",
        17 => "FileExistsError",
        20 => "NotADirectoryError",
        21 => "IsADirectoryError",
        32 => "BrokenPipeError",
        _ => "OSError",
    };
    let msg = py_errno_message(errno);
    if path.is_empty() {
        py_raise(class, &format!("[Errno {}] {}", errno, msg));
    } else {
        py_raise(
            class,
            &format!("[Errno {}] {}: {}", errno, msg, py_str_repr(path)),
        );
    }
}
// 📌 stat結果
#[derive(Clone, Debug)]
pub struct StatData {
    pub size: i64,
    pub mtime: f64,
    pub atime: f64,
    pub ctime: f64,
    pub mtime_ns: i64,
    pub atime_ns: i64,
    pub ctime_ns: i64,
    pub dev: i64,
    pub ino: i64,
    pub mode: i64,
    pub nlink: i64,
    pub uid: i64,
    pub gid: i64,
    // 💡 Windows専用（st_file_attributes / st_reparse_tag）。他OSでは0で属性も出さない
    pub file_attributes: i64,
    pub reparse_tag: i64,
    pub is_dir: bool,
    pub is_file: bool,
    pub is_symlink: bool,
}
fn time_to_f64(t: std::io::Result<std::time::SystemTime>) -> f64 {
    match t {
        Ok(t) => match t.duration_since(std::time::UNIX_EPOCH) {
            Ok(d) => d.as_secs() as f64 + d.subsec_nanos() as f64 / 1e9,
            Err(e) => -(e.duration().as_secs() as f64),
        },
        Err(_) => 0.0,
    }
}
// 📌 Windowsのファイル識別情報（安定版MetadataExtでは取れない分をWin32 APIで補う）
// 💡 volume_serial_number / file_index / number_of_links は
// 💡 std::os::windows::fs::MetadataExt の nightly 限定API（windows_by_handle）
// 💡 のため、CreateFileW + GetFileInformationByHandle を直接呼ぶ。
// 💡 Python版の st_dev=ボリュームシリアル、st_ino=ファイルインデックス、
// 💡 st_nlink=リンク数 に対応する。開けない場合はPython版の
// 💡 フォールバックと同様に0を返す（mode・時刻・サイズは別途実値を返す）。
#[cfg(windows)]
mod win_stat {
    use std::ffi::c_void;

    // 💡 BY_HANDLE_FILE_INFORMATION（FILETIMEはDWORD2個として並べる。
    // 💡 u64にするとアライメントでパディングが入って配置がずれる）
    #[repr(C)]
    #[derive(Default)]
    #[allow(dead_code)]
    struct ByHandleFileInformation {
        file_attributes: u32,
        creation_time_low: u32,
        creation_time_high: u32,
        last_access_time_low: u32,
        last_access_time_high: u32,
        last_write_time_low: u32,
        last_write_time_high: u32,
        volume_serial_number: u32,
        file_size_high: u32,
        file_size_low: u32,
        number_of_links: u32,
        file_index_high: u32,
        file_index_low: u32,
    }
    // 💡 FILE_ATTRIBUTE_TAG_INFO（GetFileInformationByHandleExのクラス9）
    #[repr(C)]
    #[derive(Default)]
    struct FileAttributeTagInfo {
        file_attributes: u32,
        reparse_tag: u32,
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn CreateFileW(
            file_name: *const u16,
            desired_access: u32,
            share_mode: u32,
            security_attributes: *mut c_void,
            creation_disposition: u32,
            flags_and_attributes: u32,
            template_file: *mut c_void,
        ) -> *mut c_void;
        fn GetFileInformationByHandle(
            file: *mut c_void,
            file_information: *mut ByHandleFileInformation,
        ) -> i32;
        fn GetFileInformationByHandleEx(
            file: *mut c_void,
            file_information_class: i32,
            file_information: *mut c_void,
            buffer_size: u32,
        ) -> i32;
        fn CloseHandle(object: *mut c_void) -> i32;
    }

    // 💡 長いパスでも開けるよう絶対パスへ \\?\ 前置を付ける（UNCは \\?\UNC\）
    fn wide_path(path: &str) -> Vec<u16> {
        let slashed = path.replace('/', "\\");
        let prefixed = if slashed.starts_with("\\\\?\\") {
            slashed
        } else if let Some(unc) = slashed.strip_prefix("\\\\") {
            format!("\\\\?\\UNC\\{}", unc)
        } else if slashed.len() >= 3
            && slashed.as_bytes()[1] == b':'
            && slashed.as_bytes()[2] == b'\\'
        {
            format!("\\\\?\\{}", slashed)
        } else {
            slashed
        };
        prefixed.encode_utf16().chain(std::iter::once(0)).collect()
    }

    // 💡 (st_dev, st_ino, st_nlink, st_reparse_tag)。取得失敗時は全て0
    pub fn file_identity(path: &str, follow: bool) -> (i64, i64, i64, i64) {
        const FILE_READ_ATTRIBUTES: u32 = 0x0000_0080;
        const FILE_SHARE_ALL: u32 = 0x0000_0001 | 0x0000_0002 | 0x0000_0004;
        const OPEN_EXISTING: u32 = 3;
        const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;
        const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
        const FILE_ATTRIBUTE_TAG_INFO_CLASS: i32 = 9;
        let wide = wide_path(path);
        let mut flags = FILE_FLAG_BACKUP_SEMANTICS;
        if !follow {
            flags |= FILE_FLAG_OPEN_REPARSE_POINT;
        }
        unsafe {
            let handle = CreateFileW(
                wide.as_ptr(),
                FILE_READ_ATTRIBUTES,
                FILE_SHARE_ALL,
                std::ptr::null_mut(),
                OPEN_EXISTING,
                flags,
                std::ptr::null_mut(),
            );
            // 💡 INVALID_HANDLE_VALUE は -1
            if handle.is_null() || handle as isize == -1 {
                return (0, 0, 0, 0);
            }
            let mut info = ByHandleFileInformation::default();
            let ok = GetFileInformationByHandle(handle, &mut info) != 0;
            let mut tag_info = FileAttributeTagInfo::default();
            let tag_ok = GetFileInformationByHandleEx(
                handle,
                FILE_ATTRIBUTE_TAG_INFO_CLASS,
                &mut tag_info as *mut FileAttributeTagInfo as *mut c_void,
                std::mem::size_of::<FileAttributeTagInfo>() as u32,
            ) != 0;
            CloseHandle(handle);
            if !ok {
                return (
                    0,
                    0,
                    0,
                    if tag_ok {
                        tag_info.reparse_tag as i64
                    } else {
                        0
                    },
                );
            }
            let ino = ((info.file_index_high as u64) << 32) | info.file_index_low as u64;
            (
                info.volume_serial_number as i64,
                ino as i64,
                info.number_of_links as i64,
                if tag_ok {
                    tag_info.reparse_tag as i64
                } else {
                    0
                },
            )
        }
    }

    // 💡 CPythonのWindows向けst_mode合成に合わせる
    // 💡 （通常ファイル0o100666、読み取り専用0o100444、ディレクトリ0o40777、
    // 💡 実行可能拡張子は実行ビット追加、シンボリックリンク0o120777）
    pub fn synthesized_mode(
        path: &str,
        file_attributes: u32,
        reparse_tag: i64,
        is_dir: bool,
        is_symlink: bool,
    ) -> i64 {
        const FILE_ATTRIBUTE_READONLY: u32 = 0x0000_0001;
        const FILE_ATTRIBUTE_DIRECTORY: u32 = 0x0000_0010;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0000_0400;
        const IO_REPARSE_TAG_MOUNT_POINT: i64 = 0xA000_0003;
        const IO_REPARSE_TAG_SYMLINK: i64 = 0xA000_000C;
        let is_link = is_symlink
            || (file_attributes & FILE_ATTRIBUTE_REPARSE_POINT != 0
                && (reparse_tag == IO_REPARSE_TAG_SYMLINK
                    || reparse_tag == IO_REPARSE_TAG_MOUNT_POINT));
        if is_link {
            return 0o120777;
        }
        let mut mode: i64 = if is_dir || file_attributes & FILE_ATTRIBUTE_DIRECTORY != 0 {
            0o040000
        } else {
            0o100000
        };
        mode |= if file_attributes & FILE_ATTRIBUTE_READONLY != 0 {
            0o444
        } else {
            0o666
        };
        let lower = path.to_lowercase();
        let executable = is_dir
            || [".exe", ".com", ".bat", ".cmd"]
                .iter()
                .any(|ext| lower.ends_with(ext));
        if executable {
            mode |= 0o111;
        }
        mode
    }

    // 💡 FILETIME（1601-01-01からの100ns単位）→ Unix epoch秒・ナノ秒
    pub fn filetime_to_unix(filetime: u64) -> (f64, i64) {
        const EPOCH_DIFF_100NS: i64 = 116_444_736_000_000_000;
        let diff = filetime as i64 - EPOCH_DIFF_100NS;
        (diff as f64 / 10_000_000.0, diff.saturating_mul(100))
    }
}

#[allow(unused_mut)]
pub fn py_stat_of(path: &str, follow: bool) -> StatData {
    let meta = if follow {
        std::fs::metadata(path)
    } else {
        std::fs::symlink_metadata(path)
    };
    let meta = match meta {
        Ok(m) => m,
        Err(e) => py_raise_os_error(&e, path),
    };
    let mtime = time_to_f64(meta.modified());
    let atime = time_to_f64(meta.accessed());
    // 💡 既定値（Unix/Windows以外）。各OSのブロックで実値へ差し替える
    #[allow(unused_assignments)]
    let mut ctime = mtime;
    let mut mtime_ns = (mtime * 1e9) as i64;
    #[allow(unused_assignments)]
    let mut atime_ns = (atime * 1e9) as i64;
    #[allow(unused_assignments)]
    let mut ctime_ns = mtime_ns;
    #[allow(unused_assignments)]
    let mut dev = 0i64;
    #[allow(unused_assignments)]
    let mut ino = 0i64;
    #[allow(unused_assignments)]
    let mut mode = 0i64;
    #[allow(unused_assignments)]
    let mut nlink = 1i64;
    #[allow(unused_assignments)]
    let mut uid = 0i64;
    #[allow(unused_assignments)]
    let mut gid = 0i64;
    let mut file_attributes = 0i64;
    let mut reparse_tag = 0i64;
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        dev = meta.dev() as i64;
        ino = meta.ino() as i64;
        mode = meta.mode() as i64;
        nlink = meta.nlink() as i64;
        uid = meta.uid() as i64;
        gid = meta.gid() as i64;
        ctime = meta.ctime() as f64 + meta.ctime_nsec() as f64 / 1e9;
        mtime_ns = meta.mtime() * 1_000_000_000 + meta.mtime_nsec();
        atime_ns = meta.atime() * 1_000_000_000 + meta.atime_nsec();
        ctime_ns = meta.ctime() * 1_000_000_000 + meta.ctime_nsec();
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        // 💡 uid/gidはPython版のWindowsでも常に0（所有者はSIDで数値IDがない）
        file_attributes = meta.file_attributes() as i64;
        let (win_dev, win_ino, win_nlink, win_tag) = win_stat::file_identity(path, follow);
        dev = win_dev;
        ino = win_ino;
        // 💡 リンク数が取れない場合はPython版フォールバック同様0のままにせず
        // 💡 最低1とする（通常ファイル・ディレクトリで0は実態と合わない）
        nlink = if win_nlink > 0 { win_nlink } else { 1 };
        reparse_tag = win_tag;
        mode = win_stat::synthesized_mode(
            path,
            meta.file_attributes(),
            reparse_tag,
            meta.is_dir(),
            meta.file_type().is_symlink(),
        );
        // 💡 Windowsのst_ctimeはメタデータ変更時刻ではなく作成時刻
        let (win_ctime, win_ctime_ns) = win_stat::filetime_to_unix(meta.creation_time());
        ctime = win_ctime;
        ctime_ns = win_ctime_ns;
        mtime_ns = win_stat::filetime_to_unix(meta.last_write_time()).1;
        atime_ns = win_stat::filetime_to_unix(meta.last_access_time()).1;
    }
    StatData {
        size: meta.len() as i64,
        mtime,
        atime,
        ctime,
        mtime_ns,
        atime_ns,
        ctime_ns,
        dev,
        ino,
        mode,
        nlink,
        uid,
        gid,
        file_attributes,
        reparse_tag,
        is_dir: meta.is_dir(),
        is_file: meta.is_file(),
        is_symlink: meta.file_type().is_symlink(),
    }
}
// 💡 同一ファイル判定。dev/inoが両方取れればそれで比べ、
// 💡 取れない場合（Windowsで開けない・FAT等で0）は正規化パスで比べる
pub fn py_same_file(a: &str, b: &str) -> bool {
    let sa = py_stat_of(a, true);
    let sb = py_stat_of(b, true);
    if sa.ino != 0 && sb.ino != 0 {
        return sa.dev == sb.dev && sa.ino == sb.ino;
    }
    let canon = |p: &str| -> String {
        let resolved = std::fs::canonicalize(p)
            .map(|x| x.to_string_lossy().to_string())
            .unwrap_or_else(|_| py_abs_path(p));
        // 💡 Windowsのcanonicalizeは \\?\ 前置を返すことがある
        let stripped = resolved
            .strip_prefix("\\\\?\\")
            .unwrap_or(&resolved)
            .to_string();
        if cfg!(windows) {
            stripped.to_lowercase()
        } else {
            stripped
        }
    };
    canon(a) == canon(b)
}
// 💡 os.stat_resultのrepr
pub fn stat_repr(st: &StatData) -> String {
    format!(
        "os.stat_result(st_mode={}, st_ino={}, st_dev={}, st_nlink={}, st_uid={}, st_gid={}, st_size={}, st_atime={}, st_mtime={}, st_ctime={})",
        st.mode, st.ino, st.dev, st.nlink, st.uid, st.gid, st.size,
        py_float_repr(st.atime), py_float_repr(st.mtime), py_float_repr(st.ctime)
    )
}
pub fn stat_attr(st: &Rc<StatData>, name: &str) -> Option<Value> {
    Some(match name {
        "st_size" => v_int(st.size),
        "st_mtime" => Value::Float(st.mtime),
        "st_atime" => Value::Float(st.atime),
        "st_ctime" => Value::Float(st.ctime),
        "st_mtime_ns" => v_int(st.mtime_ns),
        "st_atime_ns" => v_int(st.atime_ns),
        "st_ctime_ns" => v_int(st.ctime_ns),
        "st_dev" => v_int(st.dev),
        "st_ino" => v_int(st.ino),
        "st_mode" => v_int(st.mode),
        "st_nlink" => v_int(st.nlink),
        "st_uid" => v_int(st.uid),
        "st_gid" => v_int(st.gid),
        // 💡 Windows専用属性（Python版も他OSでは持たない）
        "st_file_attributes" if cfg!(windows) => v_int(st.file_attributes),
        "st_reparse_tag" if cfg!(windows) => v_int(st.reparse_tag),
        _ => return None,
    })
}
// 📌 ファイルオブジェクト
#[derive(Debug)]
pub enum FileKind {
    Real(std::fs::File),
    Mem,
    Stdin,
    Stdout,
    Stderr,
}
#[derive(Debug)]
pub struct FileData {
    pub kind: FileKind,
    pub binary: bool,
    pub encoding: String,
    pub errors: String,
    pub newline: Option<String>,
    pub closed: bool,
    pub name: String,
    pub mode: String,
    pub mem_data: Vec<u8>,
    pub mem_pos: usize,
    pub pending: Vec<u8>,
    pub append: bool,
}
impl FileData {
    pub fn is_stdin(&self) -> bool {
        matches!(self.kind, FileKind::Stdin)
    }
    pub fn is_stdout(&self) -> bool {
        matches!(self.kind, FileKind::Stdout)
    }
    pub fn is_stderr(&self) -> bool {
        matches!(self.kind, FileKind::Stderr)
    }
    pub fn is_mem(&self) -> bool {
        matches!(self.kind, FileKind::Mem)
    }
}
pub fn file_value(f: FileData) -> Value {
    Value::File(Rc::new(RefCell::new(f)))
}
pub fn py_open_file(
    path: &str,
    mode: &str,
    encoding: &str,
    errors: &str,
    newline: Option<String>,
) -> Value {
    let binary = mode.contains('b');
    let plus = mode.contains('+');
    let mut opts = std::fs::OpenOptions::new();
    let append = mode.starts_with('a');
    match mode.chars().next() {
        Some('r') => {
            opts.read(true).write(plus);
        }
        Some('w') => {
            opts.write(true).read(plus).create(true).truncate(true);
        }
        Some('a') => {
            opts.append(true).read(plus).create(true);
        }
        Some('x') => {
            opts.write(true).read(plus).create_new(true);
        }
        _ => py_raise("ValueError", &format!("invalid mode: '{}'", mode)),
    }
    let file = match opts.open(path) {
        Ok(f) => f,
        Err(e) => py_raise_os_error(&e, path),
    };
    file_value(FileData {
        kind: FileKind::Real(file),
        binary,
        encoding: if encoding.is_empty() {
            "utf-8".into()
        } else {
            encoding.into()
        },
        errors: if errors.is_empty() {
            "strict".into()
        } else {
            errors.into()
        },
        newline,
        closed: false,
        name: path.to_string(),
        mode: mode.to_string(),
        mem_data: Vec::new(),
        mem_pos: 0,
        pending: Vec::new(),
        append,
    })
}
pub fn py_string_io(initial: &str) -> Value {
    file_value(FileData {
        kind: FileKind::Mem,
        binary: false,
        encoding: "utf-8".into(),
        errors: "strict".into(),
        newline: Some("\n".into()),
        closed: false,
        name: "<StringIO>".into(),
        mode: "r+".into(),
        mem_data: initial.as_bytes().to_vec(),
        mem_pos: 0,
        pending: Vec::new(),
        append: false,
    })
}
pub fn py_bytes_io(initial: &[u8]) -> Value {
    file_value(FileData {
        kind: FileKind::Mem,
        binary: true,
        encoding: "utf-8".into(),
        errors: "strict".into(),
        newline: None,
        closed: false,
        name: "<BytesIO>".into(),
        mode: "rb+".into(),
        mem_data: initial.to_vec(),
        mem_pos: 0,
        pending: Vec::new(),
        append: false,
    })
}
fn check_open(f: &FileData) {
    if f.closed {
        py_raise("ValueError", "I/O operation on closed file");
    }
}
pub fn file_read_bytes(f: &mut FileData, n: i64) -> Vec<u8> {
    check_open(f);
    let mut out: Vec<u8> = Vec::new();
    if !f.pending.is_empty() {
        let take = if n < 0 {
            f.pending.len()
        } else {
            (n as usize).min(f.pending.len())
        };
        out.extend_from_slice(&f.pending[..take]);
        f.pending.drain(..take);
        if n >= 0 && out.len() >= n as usize {
            return out;
        }
    }
    match &mut f.kind {
        FileKind::Mem => {
            if f.mem_pos < f.mem_data.len() {
                let end = if n < 0 {
                    f.mem_data.len()
                } else {
                    (f.mem_pos + n as usize - out.len()).min(f.mem_data.len())
                };
                out.extend_from_slice(&f.mem_data[f.mem_pos..end]);
                f.mem_pos = end;
            }
            out
        }
        FileKind::Real(file) => {
            if n < 0 {
                if let Err(e) = file.read_to_end(&mut out) {
                    py_raise_os_error(&e, &f.name.clone());
                }
            } else {
                let want = n as usize - out.len();
                let mut buf = vec![0u8; want];
                let mut read = 0;
                while read < want {
                    match file.read(&mut buf[read..]) {
                        Ok(0) => break,
                        Ok(m) => read += m,
                        Err(e) => py_raise_os_error(&e, &f.name.clone()),
                    }
                }
                out.extend_from_slice(&buf[..read]);
            }
            out
        }
        FileKind::Stdin => {
            let stdin = std::io::stdin();
            let mut lock = stdin.lock();
            if n < 0 {
                let _ = lock.read_to_end(&mut out);
            } else {
                let want = n as usize - out.len();
                let mut buf = vec![0u8; want];
                let mut read = 0;
                while read < want {
                    match lock.read(&mut buf[read..]) {
                        Ok(0) => break,
                        Ok(m) => read += m,
                        Err(_) => break,
                    }
                }
                out.extend_from_slice(&buf[..read]);
            }
            out
        }
        FileKind::Stdout | FileKind::Stderr => {
            py_raise("OSError", "not readable");
        }
    }
}
fn translate_newlines(f: &FileData, text: String) -> String {
    match &f.newline {
        Some(n) if n.is_empty() => text,
        Some(_) => text,
        None => text.replace("\r\n", "\n").replace('\r', "\n"),
    }
}
pub fn file_read_text(f: &mut FileData, n: i64) -> String {
    if n < 0 {
        let data = file_read_bytes(f, -1);
        let text = py_decode_bytes(&data, &f.encoding.clone(), &f.errors.clone());
        return translate_newlines(f, text);
    }
    // 💡 文字数指定: 1バイトずつ読み、余りはpendingへ戻す
    let mut bytes: Vec<u8> = Vec::new();
    loop {
        let text = py_decode_bytes(&bytes, &f.encoding.clone(), "ignore");
        if text.chars().count() >= n as usize {
            // 💡 n文字分で切り、残りバイトをpendingへ
            let mut count = 0;
            let mut byte_end = bytes.len();
            for (idx, _) in text.char_indices() {
                if count == n as usize {
                    byte_end = idx;
                    break;
                }
                count += 1;
            }
            if count < n as usize {
                byte_end = bytes.len();
            }
            // 💡 エンコーディングがutf-8以外では近似
            let head = py_decode_bytes(
                &bytes[..byte_end.min(bytes.len())],
                &f.encoding.clone(),
                &f.errors.clone(),
            );
            let rest = bytes[byte_end.min(bytes.len())..].to_vec();
            let mut new_pending = rest;
            new_pending.extend_from_slice(&f.pending);
            f.pending = new_pending;
            return translate_newlines(f, head);
        }
        let chunk = file_read_bytes(f, 1);
        if chunk.is_empty() {
            let text = py_decode_bytes(&bytes, &f.encoding.clone(), &f.errors.clone());
            return translate_newlines(f, text);
        }
        bytes.extend_from_slice(&chunk);
    }
}
pub fn file_read_line(f: &mut FileData) -> Option<Value> {
    check_open(f);
    let mut bytes: Vec<u8> = Vec::new();
    loop {
        let chunk = file_read_bytes(f, 1);
        if chunk.is_empty() {
            break;
        }
        let b = chunk[0];
        bytes.push(b);
        if b == b'\n' {
            break;
        }
    }
    if bytes.is_empty() {
        return None;
    }
    if f.binary {
        Some(v_bytes(bytes))
    } else {
        let text = py_decode_bytes(&bytes, &f.encoding.clone(), &f.errors.clone());
        Some(v_str_owned(&translate_newlines(f, text)))
    }
}
pub fn file_write_bytes(f: &mut FileData, data: &[u8]) -> usize {
    check_open(f);
    match &mut f.kind {
        FileKind::Mem => {
            let end = f.mem_pos + data.len();
            if end > f.mem_data.len() {
                f.mem_data.resize(end, 0);
            }
            f.mem_data[f.mem_pos..end].copy_from_slice(data);
            f.mem_pos = end;
            data.len()
        }
        FileKind::Real(file) => {
            if f.append {
                let _ = file.seek(SeekFrom::End(0));
            }
            match file.write_all(data) {
                Ok(()) => data.len(),
                Err(e) => py_raise_os_error(&e, &f.name.clone()),
            }
        }
        FileKind::Stdout => {
            let stdout = std::io::stdout();
            let mut lock = stdout.lock();
            let _ = lock.write_all(data);
            let _ = lock.flush();
            data.len()
        }
        FileKind::Stderr => {
            let stderr = std::io::stderr();
            let mut lock = stderr.lock();
            let _ = lock.write_all(data);
            let _ = lock.flush();
            data.len()
        }
        FileKind::Stdin => py_raise("OSError", "not writable"),
    }
}
pub fn file_write_text(f: &mut FileData, text: &str) -> usize {
    let count = text.chars().count();
    let text_owned;
    let text = match &f.newline {
        Some(n) if !n.is_empty() && n != "\n" => {
            text_owned = text.replace('\n', n);
            &text_owned
        }
        _ => text,
    };
    let data = py_encode_str(text, &f.encoding.clone(), &f.errors.clone());
    file_write_bytes(f, &data);
    count
}
pub fn file_flush(f: &mut FileData) {
    match &mut f.kind {
        FileKind::Real(file) => {
            let _ = file.flush();
        }
        FileKind::Stdout => {
            let _ = std::io::stdout().flush();
        }
        FileKind::Stderr => {
            let _ = std::io::stderr().flush();
        }
        _ => {}
    }
}
pub fn file_close(f: &mut FileData) {
    if f.closed {
        return;
    }
    file_flush(f);
    f.closed = true;
}
// 💡 標準入出力（sys.stdin/stdout/stderr）
thread_local! {
    static STDIN_VALUE: RefCell<Option<Value>> = const { RefCell::new(None) };
    static STDOUT_VALUE: RefCell<Option<Value>> = const { RefCell::new(None) };
    static STDERR_VALUE: RefCell<Option<Value>> = const { RefCell::new(None) };
}
fn make_stdio(kind: FileKind, name: &str, mode: &str, binary: bool) -> Value {
    file_value(FileData {
        kind,
        binary,
        encoding: "utf-8".into(),
        errors: "strict".into(),
        newline: None,
        closed: false,
        name: name.into(),
        mode: mode.into(),
        mem_data: Vec::new(),
        mem_pos: 0,
        pending: Vec::new(),
        append: false,
    })
}
pub fn py_stdin_value() -> Value {
    STDIN_VALUE.with(|v| {
        let mut v = v.borrow_mut();
        if v.is_none() {
            *v = Some(make_stdio(FileKind::Stdin, "<stdin>", "r", false));
        }
        v.clone().unwrap()
    })
}
pub fn py_stdout_value() -> Value {
    STDOUT_VALUE.with(|v| {
        let mut v = v.borrow_mut();
        if v.is_none() {
            *v = Some(make_stdio(FileKind::Stdout, "<stdout>", "w", false));
        }
        v.clone().unwrap()
    })
}
pub fn py_stderr_value() -> Value {
    STDERR_VALUE.with(|v| {
        let mut v = v.borrow_mut();
        if v.is_none() {
            *v = Some(make_stdio(FileKind::Stderr, "<stderr>", "w", false));
        }
        v.clone().unwrap()
    })
}
pub fn py_set_stdio_for_test(stdin: Option<Value>, stdout: Option<Value>, stderr: Option<Value>) {
    STDIN_VALUE.with(|v| *v.borrow_mut() = stdin);
    STDOUT_VALUE.with(|v| *v.borrow_mut() = stdout);
    STDERR_VALUE.with(|v| *v.borrow_mut() = stderr);
}
pub fn py_flush_stdio() {
    if let Value::File(f) = py_stdout_value() {
        file_flush(&mut f.borrow_mut());
    }
    if let Value::File(f) = py_stderr_value() {
        file_flush(&mut f.borrow_mut());
    }
}
// 💡 環境変数
pub fn py_environ_get(name: &str) -> Option<String> {
    std::env::var(name).ok()
}
pub fn py_environ_dict() -> Value {
    let d = v_dict();
    for (k, v) in std::env::vars() {
        py_dict_set(&d, &v_str_owned(&k), &v_str_owned(&v));
    }
    d
}
// 💡 os.path相当
pub fn py_norm_path(path: &str) -> String {
    if path.is_empty() {
        return ".".to_string();
    }
    let (drive, root, parts) = py_split_path(path);
    let prefix = format!("{}{}", drive, root);
    let mut out: Vec<String> = Vec::new();
    for part in parts {
        match part.as_str() {
            "." | "" => {}
            ".." => {
                if !out.is_empty() && out.last().map(|s| s.as_str()) != Some("..") {
                    out.pop();
                } else if root.is_empty() {
                    out.push(part);
                }
            }
            _ => out.push(part),
        }
    }
    if out.is_empty() {
        if !prefix.is_empty() {
            return prefix;
        }
        return ".".to_string();
    }
    format!("{}{}", prefix, out.join(py_path_sep()))
}
// 💡 現在ディレクトリ。取得失敗（削除済みcwd等）はPython版同様
// 💡 OSErrorを送出し、黙って「.」へ倒さない
pub fn py_cwd() -> String {
    match std::env::current_dir() {
        Ok(p) => {
            let s = p.to_string_lossy().to_string();
            if cfg!(windows) {
                if let Some(unc) = s.strip_prefix("\\\\?\\UNC\\") {
                    return format!("\\\\{}", unc);
                }
                if let Some(rest) = s.strip_prefix("\\\\?\\") {
                    return rest.to_string();
                }
            }
            s
        }
        Err(e) => py_raise_os_error(&e, ""),
    }
}
pub fn py_abs_path(path: &str) -> String {
    if py_path_is_absolute(path) {
        return py_norm_path(path);
    }
    let cwd = py_cwd();
    py_norm_path(&format!("{}{}{}", cwd, py_path_sep(), path))
}
pub fn py_rel_path(path: &str, start: &str) -> String {
    let abs_path = py_abs_path(path);
    let abs_start = py_abs_path(start);
    let (_, _, path_parts) = py_split_path(&abs_path);
    let (_, _, start_parts) = py_split_path(&abs_start);
    let mut i = 0;
    while i < path_parts.len() && i < start_parts.len() && path_parts[i] == start_parts[i] {
        i += 1;
    }
    let mut out: Vec<String> = vec!["..".to_string(); start_parts.len() - i];
    out.extend_from_slice(&path_parts[i..]);
    if out.is_empty() {
        ".".to_string()
    } else {
        out.join(py_path_sep())
    }
}
pub fn py_common_path(paths: &[String]) -> String {
    if paths.is_empty() {
        py_raise("ValueError", "commonpath() arg is an empty sequence");
    }
    let mut split: Vec<Vec<String>> = Vec::new();
    let mut drive_root = (String::new(), String::new());
    for (i, p) in paths.iter().enumerate() {
        let (d, r, parts) = py_split_path(&py_norm_path(p));
        if i == 0 {
            drive_root = (d, r);
        } else if d != drive_root.0 || r.is_empty() != drive_root.1.is_empty() {
            py_raise("ValueError", "Can't mix absolute and relative paths");
        }
        split.push(parts);
    }
    let mut common: Vec<String> = Vec::new();
    for i in 0..split[0].len() {
        let part = &split[0][i];
        if split[1..]
            .iter()
            .all(|parts| i < parts.len() && &parts[i] == part)
        {
            common.push(part.clone());
        } else {
            break;
        }
    }
    py_join_path_parts(&drive_root.0, &drive_root.1, &common)
}
// 💡 ホームディレクトリ（Python版の解決順に合わせる）
// 💡 Windows: USERPROFILE → HOMEDRIVE+HOMEPATH（HOMEは使わない）
// 💡 Unix: HOME（pwdフォールバックは未実装で、無ければNone）
pub fn py_home_dir() -> Option<String> {
    let non_empty =
        |name: &str| -> Option<String> { std::env::var(name).ok().filter(|v| !v.is_empty()) };
    if cfg!(windows) {
        if let Some(profile) = non_empty("USERPROFILE") {
            return Some(profile);
        }
        if let Some(home_path) = non_empty("HOMEPATH") {
            let drive = non_empty("HOMEDRIVE").unwrap_or_default();
            return Some(format!("{}{}", drive, home_path));
        }
        None
    } else {
        non_empty("HOME")
    }
}
pub fn py_expand_user(s: &str) -> String {
    let Some(rest) = s.strip_prefix('~') else {
        return s.to_string();
    };
    let is_sep = |c: char| c == '/' || (cfg!(windows) && c == '\\');
    if rest.is_empty() || rest.starts_with(is_sep) {
        // 💡 os.path.expanduserは解決できなければ入力をそのまま返す
        if let Some(home) = py_home_dir() {
            let trimmed = home.trim_end_matches(['/', '\\']);
            let home = if trimmed.is_empty() {
                home.as_str()
            } else {
                trimmed
            };
            let rest = if cfg!(windows) {
                rest.replace('/', "\\")
            } else {
                rest.to_string()
            };
            if rest.is_empty() {
                return home.to_string();
            }
            return format!("{}{}", home.trim_end_matches(['/', '\\']), rest);
        }
        return s.to_string();
    }
    // 💡 ~user形式: Windowsでは自分のホーム末尾がUSERNAMEと一致する場合だけ
    // 💡 末尾を差し替える（Python版ntpath.expanduserと同じ慎重な扱い）。
    // 💡 Unixの他ユーザー解決（pwd）は未実装でそのまま返す
    if cfg!(windows) {
        let name_end = rest.find(is_sep).unwrap_or(rest.len());
        let (user, tail) = rest.split_at(name_end);
        if let (Some(home), Some(current)) = (py_home_dir(), std::env::var("USERNAME").ok()) {
            let home_trimmed = home.trim_end_matches(['/', '\\']);
            let base = home_trimmed.rsplit(['/', '\\']).next().unwrap_or("");
            if base.eq_ignore_ascii_case(&current) {
                let parent = &home_trimmed[..home_trimmed.len() - base.len()];
                let tail = tail.replace('/', "\\");
                return format!("{}{}{}", parent, user, tail);
            }
        }
    }
    s.to_string()
}
// 💡 fnmatch相当（* ? [seq] [!seq]）
pub fn py_fn_match(name: &str, pattern: &str) -> bool {
    let n: Vec<char> = name.chars().collect();
    let p: Vec<char> = pattern.chars().collect();
    fn inner(n: &[char], p: &[char]) -> bool {
        if p.is_empty() {
            return n.is_empty();
        }
        match p[0] {
            '*' => {
                for i in 0..=n.len() {
                    if inner(&n[i..], &p[1..]) {
                        return true;
                    }
                }
                false
            }
            '?' => !n.is_empty() && inner(&n[1..], &p[1..]),
            '[' => {
                if n.is_empty() {
                    return false;
                }
                let mut j = 1;
                let negate = j < p.len() && (p[j] == '!' || p[j] == '^');
                if negate {
                    j += 1;
                }
                if j < p.len() && p[j] == ']' {
                    j += 1;
                }
                while j < p.len() && p[j] != ']' {
                    j += 1;
                }
                if j >= p.len() {
                    return n[0] == '[' && inner(&n[1..], &p[1..]);
                }
                let start = if negate { 2 } else { 1 };
                let mut matched = false;
                let mut k = start;
                while k < j {
                    if k + 2 < j && p[k + 1] == '-' {
                        if p[k] <= n[0] && n[0] <= p[k + 2] {
                            matched = true;
                        }
                        k += 3;
                    } else {
                        if p[k] == n[0] {
                            matched = true;
                        }
                        k += 1;
                    }
                }
                (matched != negate) && inner(&n[1..], &p[j + 1..])
            }
            c => !n.is_empty() && n[0] == c && inner(&n[1..], &p[1..]),
        }
    }
    inner(&n, &p)
}
pub fn py_path_glob(base: &str, pattern: &str) -> Vec<String> {
    let parts: Vec<&str> = pattern.split('/').collect();
    let mut out: Vec<String> = Vec::new();
    fn walk(dir: &str, parts: &[&str], idx: usize, out: &mut Vec<String>) {
        if idx == parts.len() {
            out.push(dir.to_string());
            return;
        }
        let part = parts[idx];
        if part == "**" {
            walk(dir, parts, idx + 1, out);
            if let Ok(entries) = std::fs::read_dir(dir) {
                for e in entries.flatten() {
                    if e.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                        walk(
                            &format!(
                                "{}{}{}",
                                dir,
                                py_path_sep(),
                                e.file_name().to_string_lossy()
                            ),
                            parts,
                            idx,
                            out,
                        );
                    }
                }
            }
            return;
        }
        if let Ok(entries) = std::fs::read_dir(dir) {
            for e in entries.flatten() {
                let name = e.file_name().to_string_lossy().to_string();
                if py_fn_match(&name, part) {
                    walk(
                        &format!("{}{}{}", dir, py_path_sep(), name),
                        parts,
                        idx + 1,
                        out,
                    );
                }
            }
        }
    }
    walk(base, &parts, 0, &mut out);
    out
}
// 📌 Path属性
pub fn path_attr(path: &Rc<str>, name: &str) -> Option<Value> {
    let s = path.to_string();
    type PathMethod = Box<dyn Fn(&str, &[Value], &Kwargs) -> Value>;
    let method = |n: &'static str, f: PathMethod| -> Value {
        let ss = s.clone();
        v_func(
            n,
            Rc::new(move |args: &[Value], kw: &Kwargs| f(&ss, args, kw)),
        )
    };
    Some(match name {
        "name" => v_str_owned(&py_path_name(&s)),
        "suffix" => v_str_owned(&py_path_suffix(&s)),
        "suffixes" => v_list(
            py_path_suffixes(&s)
                .iter()
                .map(|x| v_str_owned(x))
                .collect(),
        ),
        "stem" => v_str_owned(&py_path_stem(&s)),
        "parent" => Value::Path(Rc::from(py_path_parent(&s).as_str())),
        "parents" => {
            let mut out = Vec::new();
            let mut cur = py_path_parent(&s);
            loop {
                out.push(Value::Path(Rc::from(cur.as_str())));
                let next = py_path_parent(&cur);
                if next == cur {
                    break;
                }
                cur = next;
            }
            v_tuple(out)
        }
        "parts" => v_tuple(py_path_parts(&s).iter().map(|x| v_str_owned(x)).collect()),
        "anchor" => v_str_owned(&py_path_anchor(&s)),
        "drive" => v_str_owned(&py_path_drive(&s)),
        "root" => v_str_owned(&py_path_root(&s)),
        "is_absolute" => method(
            "is_absolute",
            Box::new(|s, _a, _k| Value::Bool(py_path_is_absolute(s))),
        ),
        "with_name" => method(
            "with_name",
            Box::new(|s, args, _k| {
                Value::Path(Rc::from(
                    py_path_with_name(s, &py_arg_str(&args[0])).as_str(),
                ))
            }),
        ),
        "with_suffix" => method(
            "with_suffix",
            Box::new(|s, args, _k| {
                Value::Path(Rc::from(
                    py_path_with_suffix(s, &py_arg_str(&args[0])).as_str(),
                ))
            }),
        ),
        "with_stem" => method(
            "with_stem",
            Box::new(|s, args, _k| {
                Value::Path(Rc::from(
                    py_path_with_name(s, &format!("{}{}", py_arg_str(&args[0]), py_path_suffix(s)))
                        .as_str(),
                ))
            }),
        ),
        "joinpath" => method(
            "joinpath",
            Box::new(|s, args, _k| {
                let mut out = s.to_string();
                for a in args {
                    out = py_path_join_str(&out, &py_to_path_str(a));
                }
                Value::Path(Rc::from(out.as_str()))
            }),
        ),
        "relative_to" => method(
            "relative_to",
            Box::new(|s, args, _k| {
                Value::Path(Rc::from(
                    py_path_relative_to(s, &py_to_path_str(&args[0])).as_str(),
                ))
            }),
        ),
        "is_relative_to" => method(
            "is_relative_to",
            Box::new(|s, args, _k| {
                let parts = py_path_parts(s);
                let other = py_path_parts(&py_to_path_str(&args[0]));
                Value::Bool(parts.len() >= other.len() && parts[..other.len()] == other[..])
            }),
        ),
        "resolve" => method(
            "resolve",
            Box::new(|s, _a, _k| Value::Path(Rc::from(py_path_resolve(s).as_str()))),
        ),
        "absolute" => method(
            "absolute",
            Box::new(|s, _a, _k| {
                if py_path_is_absolute(s) {
                    return Value::Path(Rc::from(s));
                }
                Value::Path(Rc::from(py_path_join_str(&py_cwd(), s).as_str()))
            }),
        ),
        "exists" => method(
            "exists",
            Box::new(|s, _a, _k| Value::Bool(std::fs::metadata(s).is_ok())),
        ),
        "is_dir" => method(
            "is_dir",
            Box::new(|s, _a, _k| {
                Value::Bool(std::fs::metadata(s).map(|m| m.is_dir()).unwrap_or(false))
            }),
        ),
        "is_file" => method(
            "is_file",
            Box::new(|s, _a, _k| {
                Value::Bool(std::fs::metadata(s).map(|m| m.is_file()).unwrap_or(false))
            }),
        ),
        "is_symlink" => method(
            "is_symlink",
            Box::new(|s, _a, _k| {
                Value::Bool(
                    std::fs::symlink_metadata(s)
                        .map(|m| m.file_type().is_symlink())
                        .unwrap_or(false),
                )
            }),
        ),
        "stat" => method(
            "stat",
            Box::new(|s, _a, _k| Value::Stat(Rc::new(py_stat_of(s, true)))),
        ),
        "lstat" => method(
            "lstat",
            Box::new(|s, _a, _k| Value::Stat(Rc::new(py_stat_of(s, false)))),
        ),
        "iterdir" => method(
            "iterdir",
            Box::new(|s, _a, _k| match std::fs::read_dir(s) {
                Ok(entries) => v_list(
                    entries
                        .flatten()
                        .map(|e| {
                            Value::Path(Rc::from(
                                py_path_join_str(s, &e.file_name().to_string_lossy()).as_str(),
                            ))
                        })
                        .collect(),
                ),
                Err(e) => py_raise_os_error(&e, s),
            }),
        ),
        "mkdir" => method(
            "mkdir",
            Box::new(|s, _args, kw| {
                let parents = kw_get(kw, "parents").map(py_truthy).unwrap_or(false);
                let exist_ok = kw_get(kw, "exist_ok").map(py_truthy).unwrap_or(false);
                let result = if parents {
                    std::fs::create_dir_all(s)
                } else {
                    std::fs::create_dir(s)
                };
                match result {
                    Ok(()) => Value::None,
                    Err(e) if exist_ok && e.kind() == std::io::ErrorKind::AlreadyExists => {
                        Value::None
                    }
                    Err(e) => py_raise_os_error(&e, s),
                }
            }),
        ),
        "rmdir" => method(
            "rmdir",
            Box::new(|s, _a, _k| match std::fs::remove_dir(s) {
                Ok(()) => Value::None,
                Err(e) => py_raise_os_error(&e, s),
            }),
        ),
        "unlink" => method(
            "unlink",
            Box::new(|s, _args, kw| {
                let missing_ok = kw_get(kw, "missing_ok").map(py_truthy).unwrap_or(false);
                match std::fs::remove_file(s) {
                    Ok(()) => Value::None,
                    Err(e) if missing_ok && e.kind() == std::io::ErrorKind::NotFound => Value::None,
                    Err(e) => py_raise_os_error(&e, s),
                }
            }),
        ),
        "touch" => method(
            "touch",
            Box::new(|s, _args, kw| {
                let exist_ok = kw_get(kw, "exist_ok").map(py_truthy).unwrap_or(true);
                if !exist_ok && std::fs::metadata(s).is_ok() {
                    py_raise(
                        "FileExistsError",
                        &format!("[Errno 17] File exists: {}", py_str_repr(s)),
                    );
                }
                match std::fs::OpenOptions::new()
                    .create(true)
                    .write(true)
                    .truncate(false)
                    .open(s)
                {
                    Ok(_) => Value::None,
                    Err(e) => py_raise_os_error(&e, s),
                }
            }),
        ),
        "read_text" => method(
            "read_text",
            Box::new(|s, _args, kw| {
                let encoding = kw_get(kw, "encoding")
                    .filter(|v| !v.is_none())
                    .map(py_arg_str)
                    .unwrap_or_else(|| "utf-8".into());
                let errors = kw_get(kw, "errors")
                    .filter(|v| !v.is_none())
                    .map(py_arg_str)
                    .unwrap_or_else(|| "strict".into());
                match std::fs::read(s) {
                    Ok(data) => {
                        let text = py_decode_bytes(&data, &encoding, &errors);
                        v_str_owned(&text.replace("\r\n", "\n").replace('\r', "\n"))
                    }
                    Err(e) => py_raise_os_error(&e, s),
                }
            }),
        ),
        "read_bytes" => method(
            "read_bytes",
            Box::new(|s, _a, _k| match std::fs::read(s) {
                Ok(data) => v_bytes(data),
                Err(e) => py_raise_os_error(&e, s),
            }),
        ),
        "write_text" => method(
            "write_text",
            Box::new(|s, args, kw| {
                let encoding = kw_get(kw, "encoding")
                    .filter(|v| !v.is_none())
                    .map(py_arg_str)
                    .unwrap_or_else(|| "utf-8".into());
                let errors = kw_get(kw, "errors")
                    .filter(|v| !v.is_none())
                    .map(py_arg_str)
                    .unwrap_or_else(|| "strict".into());
                let text = py_arg_str(&args[0]);
                let count = text.chars().count();
                match std::fs::write(s, py_encode_str(&text, &encoding, &errors)) {
                    Ok(()) => v_int(count as i64),
                    Err(e) => py_raise_os_error(&e, s),
                }
            }),
        ),
        "write_bytes" => method(
            "write_bytes",
            Box::new(|s, args, _k| {
                let data = py_arg_bytes(&args[0]);
                let count = data.len();
                match std::fs::write(s, data) {
                    Ok(()) => v_int(count as i64),
                    Err(e) => py_raise_os_error(&e, s),
                }
            }),
        ),
        "open" => method(
            "open",
            Box::new(|s, args, kw| {
                let mode = kw_get(kw, "mode")
                    .map(py_arg_str)
                    .or_else(|| args.first().map(py_arg_str))
                    .unwrap_or_else(|| "r".into());
                let encoding = kw_get(kw, "encoding")
                    .filter(|v| !v.is_none())
                    .map(py_arg_str)
                    .unwrap_or_default();
                let errors = kw_get(kw, "errors")
                    .filter(|v| !v.is_none())
                    .map(py_arg_str)
                    .unwrap_or_default();
                let newline = kw_get(kw, "newline").map(|v| {
                    if v.is_none() {
                        String::new()
                    } else {
                        py_arg_str(v)
                    }
                });
                py_open_file(s, &mode, &encoding, &errors, newline)
            }),
        ),
        "rename" | "replace" => method(
            "rename",
            Box::new(|s, args, _k| {
                let target = py_to_path_str(&args[0]);
                match std::fs::rename(s, &target) {
                    Ok(()) => Value::Path(Rc::from(target.as_str())),
                    Err(e) => py_raise_os_error(&e, s),
                }
            }),
        ),
        "samefile" => method(
            "samefile",
            Box::new(|s, args, _k| Value::Bool(py_same_file(s, &py_to_path_str(&args[0])))),
        ),
        "expanduser" => method(
            "expanduser",
            Box::new(|s, _a, _k| {
                // 💡 Path.expanduserは解決できない場合RuntimeError
                // 💡 （os.path.expanduserはそのまま返す点が違う）
                if s.starts_with('~') && py_home_dir().is_none() {
                    py_raise("RuntimeError", "Can't determine home directory");
                }
                Value::Path(Rc::from(py_new_path(&py_expand_user(s)).as_str()))
            }),
        ),
        "glob" => method(
            "glob",
            Box::new(|s, args, _k| {
                v_list(
                    py_path_glob(s, &py_arg_str(&args[0]))
                        .iter()
                        .map(|p| Value::Path(Rc::from(p.as_str())))
                        .collect(),
                )
            }),
        ),
        "rglob" => method(
            "rglob",
            Box::new(|s, args, _k| {
                v_list(
                    py_path_glob(s, &format!("**/{}", py_arg_str(&args[0])))
                        .iter()
                        .map(|p| Value::Path(Rc::from(p.as_str())))
                        .collect(),
                )
            }),
        ),
        "home" => method(
            "home",
            Box::new(|_s, _a, _k| match py_home_dir() {
                Some(home) => Value::Path(Rc::from(py_new_path(&home).as_str())),
                None => py_raise("RuntimeError", "Can't determine home directory"),
            }),
        ),
        "cwd" => method(
            "cwd",
            Box::new(|_s, _a, _k| Value::Path(Rc::from(py_new_path(&py_cwd()).as_str()))),
        ),
        "as_posix" => method(
            "as_posix",
            Box::new(|s, _a, _k| v_str_owned(&s.replace('\\', "/"))),
        ),
        "match" => method(
            "match",
            Box::new(|s, args, _k| {
                Value::Bool(py_fn_match(&py_path_name(s), &py_arg_str(&args[0])))
            }),
        ),
        _ => return None,
    })
}
// 📌 ファイル属性
pub fn file_attr(f: &Rc<RefCell<FileData>>, name: &str) -> Option<Value> {
    let f2 = f.clone();
    type FileMethod = Box<dyn Fn(&mut FileData, &[Value], &Kwargs) -> Value>;
    let method = |n: &'static str, func: FileMethod| -> Value {
        let ff = f2.clone();
        v_func(
            n,
            Rc::new(move |args: &[Value], kw: &Kwargs| func(&mut ff.borrow_mut(), args, kw)),
        )
    };
    Some(match name {
        "closed" => Value::Bool(f.borrow().closed),
        "name" => v_str_owned(&f.borrow().name),
        "mode" => v_str_owned(&f.borrow().mode),
        "encoding" => {
            let fb = f.borrow();
            if fb.binary {
                Value::None
            } else {
                v_str_owned(&fb.encoding)
            }
        }
        "buffer" => {
            let fb = f.borrow();
            if fb.binary {
                return None;
            }
            let kind = match &fb.kind {
                FileKind::Stdin => FileKind::Stdin,
                FileKind::Stdout => FileKind::Stdout,
                FileKind::Stderr => FileKind::Stderr,
                _ => return None,
            };
            make_stdio(
                kind,
                &fb.name.clone(),
                if fb.mode.starts_with('r') { "rb" } else { "wb" },
                true,
            )
        }
        "read" => method(
            "read",
            Box::new(|f, args, _kw| {
                let n = args
                    .first()
                    .filter(|v| !v.is_none())
                    .map(py_to_i64_value)
                    .unwrap_or(-1);
                if f.binary {
                    v_bytes(file_read_bytes(f, n))
                } else {
                    v_str_owned(&file_read_text(f, n))
                }
            }),
        ),
        "readline" => method(
            "readline",
            Box::new(|f, args, _kw| {
                let _ = args;
                match file_read_line(f) {
                    Some(v) => v,
                    None => {
                        if f.binary {
                            v_bytes(vec![])
                        } else {
                            v_str("")
                        }
                    }
                }
            }),
        ),
        "readlines" => method(
            "readlines",
            Box::new(|f, _args, _kw| {
                let mut out = Vec::new();
                while let Some(line) = file_read_line(f) {
                    out.push(line);
                }
                v_list(out)
            }),
        ),
        "write" => method(
            "write",
            Box::new(|f, args, _kw| {
                if f.binary {
                    v_int(file_write_bytes(f, &py_arg_bytes(&args[0])) as i64)
                } else {
                    v_int(file_write_text(f, &py_arg_str(&args[0])) as i64)
                }
            }),
        ),
        "writelines" => method(
            "writelines",
            Box::new(|f, args, _kw| {
                for line in py_iter_items(&args[0]) {
                    if f.binary {
                        file_write_bytes(f, &py_arg_bytes(&line));
                    } else {
                        file_write_text(f, &py_arg_str(&line));
                    }
                }
                Value::None
            }),
        ),
        "flush" => method(
            "flush",
            Box::new(|f, _a, _k| {
                file_flush(f);
                Value::None
            }),
        ),
        "close" => method(
            "close",
            Box::new(|f, _a, _k| {
                file_close(f);
                Value::None
            }),
        ),
        "seek" => method(
            "seek",
            Box::new(|f, args, _kw| {
                check_open(f);
                let offset = py_to_i64_value(&args[0]);
                let whence = args.get(1).map(py_to_i64_value).unwrap_or(0);
                f.pending.clear();
                match &mut f.kind {
                    FileKind::Mem => {
                        f.mem_pos = match whence {
                            0 => offset as usize,
                            1 => (f.mem_pos as i64 + offset) as usize,
                            2 => (f.mem_data.len() as i64 + offset) as usize,
                            _ => py_raise("ValueError", "invalid whence"),
                        };
                        v_int(f.mem_pos as i64)
                    }
                    FileKind::Real(file) => {
                        let pos = match whence {
                            0 => SeekFrom::Start(offset as u64),
                            1 => SeekFrom::Current(offset),
                            2 => SeekFrom::End(offset),
                            _ => py_raise("ValueError", "invalid whence"),
                        };
                        match file.seek(pos) {
                            Ok(p) => v_int(p as i64),
                            Err(e) => py_raise_os_error(&e, &f.name.clone()),
                        }
                    }
                    _ => py_raise("OSError", "not seekable"),
                }
            }),
        ),
        "tell" => method(
            "tell",
            Box::new(|f, _a, _k| {
                check_open(f);
                match &mut f.kind {
                    FileKind::Mem => v_int(f.mem_pos as i64),
                    FileKind::Real(file) => match file.stream_position() {
                        Ok(p) => v_int(p as i64 - f.pending.len() as i64),
                        Err(e) => py_raise_os_error(&e, &f.name.clone()),
                    },
                    _ => py_raise("OSError", "not seekable"),
                }
            }),
        ),
        "truncate" => method(
            "truncate",
            Box::new(|f, args, _kw| {
                check_open(f);
                let size_arg = args.first().filter(|v| !v.is_none()).map(py_to_i64_value);
                match &mut f.kind {
                    FileKind::Mem => {
                        let size = size_arg.unwrap_or(f.mem_pos as i64);
                        f.mem_data.resize(size as usize, 0);
                        v_int(size)
                    }
                    FileKind::Real(file) => {
                        let size = match size_arg {
                            Some(s) => s,
                            None => file.stream_position().unwrap_or(0) as i64,
                        };
                        match file.set_len(size as u64) {
                            Ok(()) => v_int(size),
                            Err(e) => py_raise_os_error(&e, &f.name.clone()),
                        }
                    }
                    _ => py_raise("OSError", "not writable"),
                }
            }),
        ),
        "readable" => method(
            "readable",
            Box::new(|f, _a, _k| {
                Value::Bool(f.mode.contains('r') || f.mode.contains('+') || f.is_stdin())
            }),
        ),
        "writable" => method(
            "writable",
            Box::new(|f, _a, _k| {
                Value::Bool(
                    f.mode.chars().any(|c| "wax+".contains(c)) || f.is_stdout() || f.is_stderr(),
                )
            }),
        ),
        "seekable" => method(
            "seekable",
            Box::new(|f, _a, _k| Value::Bool(!f.is_stdin() && !f.is_stdout() && !f.is_stderr())),
        ),
        "isatty" => method(
            "isatty",
            Box::new(|f, _a, _k| {
                // 💡 簡略化: 標準入出力が端末かどうかは環境変数で判定しない
                let _ = f;
                Value::Bool(false)
            }),
        ),
        "reconfigure" => method(
            "reconfigure",
            Box::new(|f, _args, kw| {
                if let Some(v) = kw_get(kw, "encoding").filter(|v| !v.is_none()) {
                    f.encoding = py_arg_str(v);
                }
                if let Some(v) = kw_get(kw, "errors").filter(|v| !v.is_none()) {
                    f.errors = py_arg_str(v);
                }
                if let Some(v) = kw_get(kw, "newline") {
                    f.newline = Some(if v.is_none() {
                        String::new()
                    } else {
                        py_arg_str(v)
                    });
                }
                Value::None
            }),
        ),
        "getvalue" => method(
            "getvalue",
            Box::new(|f, _a, _k| {
                if f.binary {
                    v_bytes(f.mem_data.clone())
                } else {
                    v_str_owned(&py_decode_bytes(
                        &f.mem_data.clone(),
                        &f.encoding.clone(),
                        &f.errors.clone(),
                    ))
                }
            }),
        ),
        "__enter__" => {
            let ff = f.clone();
            v_func(
                "__enter__",
                Rc::new(move |_a: &[Value], _k: &Kwargs| Value::File(ff.clone())),
            )
        }
        "__exit__" => method(
            "__exit__",
            Box::new(|f, _a, _k| {
                file_close(f);
                Value::Bool(false)
            }),
        ),
        _ => return None,
    })
}
// 📌 os / os.path / pathlib / io モジュール登録
pub fn py_register_os_module(attrs: &mut HashMap<String, Value>) {
    if cfg!(windows) {
        attrs.insert("name".into(), v_str("nt"));
        attrs.insert("sep".into(), v_str("\\"));
        attrs.insert("altsep".into(), v_str("/"));
        attrs.insert("pathsep".into(), v_str(";"));
        attrs.insert("linesep".into(), v_str("\r\n"));
        attrs.insert("devnull".into(), v_str("nul"));
    } else {
        attrs.insert("name".into(), v_str("posix"));
        attrs.insert("sep".into(), v_str("/"));
        attrs.insert("altsep".into(), Value::None);
        attrs.insert("pathsep".into(), v_str(":"));
        attrs.insert("linesep".into(), v_str("\n"));
        attrs.insert("devnull".into(), v_str("/dev/null"));
    }
    attrs.insert("curdir".into(), v_str("."));
    attrs.insert("pardir".into(), v_str(".."));
    attrs.insert("extsep".into(), v_str("."));
    attrs.insert("environ".into(), py_environ_dict());
    attrs.insert("R_OK".into(), v_int(4));
    attrs.insert("W_OK".into(), v_int(2));
    attrs.insert("X_OK".into(), v_int(1));
    attrs.insert("F_OK".into(), v_int(0));
    attrs.insert(
        "getcwd".into(),
        v_func(
            "getcwd",
            Rc::new(|_a: &[Value], _k: &Kwargs| v_str_owned(&py_cwd())),
        ),
    );
    attrs.insert(
        "chdir".into(),
        v_func(
            "chdir",
            Rc::new(|args: &[Value], _k: &Kwargs| {
                let path = py_to_path_str(&args[0]);
                match std::env::set_current_dir(&path) {
                    Ok(()) => Value::None,
                    Err(e) => py_raise_os_error(&e, &path),
                }
            }),
        ),
    );
    attrs.insert(
        "listdir".into(),
        v_func(
            "listdir",
            Rc::new(|args: &[Value], _k: &Kwargs| {
                let path = args
                    .first()
                    .filter(|v| !v.is_none())
                    .map(py_to_path_str)
                    .unwrap_or_else(|| ".".into());
                match std::fs::read_dir(&path) {
                    Ok(entries) => v_list(
                        entries
                            .flatten()
                            .map(|e| v_str_owned(&e.file_name().to_string_lossy()))
                            .collect(),
                    ),
                    Err(e) => py_raise_os_error(&e, &path),
                }
            }),
        ),
    );
    attrs.insert(
        "walk".into(),
        v_func(
            "walk",
            Rc::new(|args: &[Value], kw: &Kwargs| {
                let top = py_to_path_str(&args[0]);
                let topdown = kw_get(kw, "topdown").map(py_truthy).unwrap_or(true);
                let onerror = kw_get(kw, "onerror").cloned();
                let mut out: Vec<Value> = Vec::new();
                fn walk(dir: &str, topdown: bool, onerror: &Option<Value>, out: &mut Vec<Value>) {
                    let entries = match std::fs::read_dir(dir) {
                        Ok(e) => e,
                        Err(err) => {
                            if let Some(cb) = onerror {
                                let _ = err;
                                py_call(
                                    cb,
                                    &[py_exc(
                                        "OSError",
                                        &format!(
                                            "[Errno 2] No such file or directory: {}",
                                            py_str_repr(dir)
                                        ),
                                    )],
                                    &Vec::new(),
                                );
                            }
                            return;
                        }
                    };
                    let mut dirs: Vec<Value> = Vec::new();
                    let mut files: Vec<Value> = Vec::new();
                    let mut dir_names: Vec<String> = Vec::new();
                    for e in entries.flatten() {
                        let name = e.file_name().to_string_lossy().to_string();
                        if e.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                            dir_names.push(name.clone());
                            dirs.push(v_str_owned(&name));
                        } else {
                            files.push(v_str_owned(&name));
                        }
                    }
                    let entry = v_tuple(vec![v_str_owned(dir), v_list(dirs), v_list(files)]);
                    if topdown {
                        out.push(entry.clone());
                    }
                    for d in dir_names {
                        walk(
                            &format!("{}{}{}", dir, py_path_sep(), d),
                            topdown,
                            onerror,
                            out,
                        );
                    }
                    if !topdown {
                        out.push(entry);
                    }
                }
                walk(&top, topdown, &onerror, &mut out);
                v_list(out)
            }),
        ),
    );
    attrs.insert(
        "access".into(),
        v_func(
            "access",
            Rc::new(|args: &[Value], _k: &Kwargs| {
                let path = py_to_path_str(&args[0]);
                let mode = py_to_i64_value(&args[1]);
                let meta = match std::fs::metadata(&path) {
                    Ok(m) => m,
                    Err(_) => return Value::Bool(false),
                };
                if mode == 0 {
                    return Value::Bool(true);
                }
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    let perm = meta.permissions().mode();
                    if mode & 4 != 0 && perm & 0o400 == 0 {
                        return Value::Bool(false);
                    }
                    if mode & 2 != 0 && perm & 0o200 == 0 {
                        return Value::Bool(false);
                    }
                    if mode & 1 != 0 && perm & 0o100 == 0 {
                        return Value::Bool(false);
                    }
                }
                #[cfg(not(unix))]
                {
                    if mode & 2 != 0 && meta.permissions().readonly() {
                        return Value::Bool(false);
                    }
                }
                Value::Bool(true)
            }),
        ),
    );
    let two_path = |name: &'static str, f: fn(&str, &str) -> std::io::Result<()>| -> Value {
        v_func(
            name,
            Rc::new(move |args: &[Value], _k: &Kwargs| {
                let src = py_to_path_str(&args[0]);
                let dst = py_to_path_str(&args[1]);
                match f(&src, &dst) {
                    Ok(()) => Value::None,
                    Err(e) => py_raise_os_error(&e, &src),
                }
            }),
        )
    };
    attrs.insert(
        "link".into(),
        two_path("link", |a, b| std::fs::hard_link(a, b)),
    );
    #[cfg(unix)]
    attrs.insert(
        "symlink".into(),
        two_path("symlink", |a, b| std::os::unix::fs::symlink(a, b)),
    );
    #[cfg(not(unix))]
    attrs.insert(
        "symlink".into(),
        two_path("symlink", |a, b| std::os::windows::fs::symlink_file(a, b)),
    );
    attrs.insert(
        "replace".into(),
        two_path("replace", |a, b| std::fs::rename(a, b)),
    );
    attrs.insert(
        "rename".into(),
        two_path("rename", |a, b| std::fs::rename(a, b)),
    );
    attrs.insert(
        "readlink".into(),
        v_func(
            "readlink",
            Rc::new(|args: &[Value], _k: &Kwargs| {
                let path = py_to_path_str(&args[0]);
                match std::fs::read_link(&path) {
                    Ok(p) => v_str_owned(&p.to_string_lossy()),
                    Err(e) => py_raise_os_error(&e, &path),
                }
            }),
        ),
    );
    let one_path = |name: &'static str, f: fn(&str) -> std::io::Result<()>| -> Value {
        v_func(
            name,
            Rc::new(move |args: &[Value], _k: &Kwargs| {
                let path = py_to_path_str(&args[0]);
                match f(&path) {
                    Ok(()) => Value::None,
                    Err(e) => py_raise_os_error(&e, &path),
                }
            }),
        )
    };
    attrs.insert(
        "remove".into(),
        one_path("remove", |p| std::fs::remove_file(p)),
    );
    attrs.insert(
        "unlink".into(),
        one_path("unlink", |p| std::fs::remove_file(p)),
    );
    attrs.insert(
        "mkdir".into(),
        one_path("mkdir", |p| std::fs::create_dir(p)),
    );
    attrs.insert(
        "rmdir".into(),
        one_path("rmdir", |p| std::fs::remove_dir(p)),
    );
    attrs.insert(
        "makedirs".into(),
        v_func(
            "makedirs",
            Rc::new(|args: &[Value], kw: &Kwargs| {
                let path = py_to_path_str(&args[0]);
                let exist_ok = kw_get(kw, "exist_ok").map(py_truthy).unwrap_or(false);
                match std::fs::create_dir_all(&path) {
                    Ok(()) => Value::None,
                    Err(e) if exist_ok && e.kind() == std::io::ErrorKind::AlreadyExists => {
                        Value::None
                    }
                    Err(e) => py_raise_os_error(&e, &path),
                }
            }),
        ),
    );
    attrs.insert(
        "stat".into(),
        v_func(
            "stat",
            Rc::new(|args: &[Value], _k: &Kwargs| {
                Value::Stat(Rc::new(py_stat_of(&py_to_path_str(&args[0]), true)))
            }),
        ),
    );
    attrs.insert(
        "lstat".into(),
        v_func(
            "lstat",
            Rc::new(|args: &[Value], _k: &Kwargs| {
                Value::Stat(Rc::new(py_stat_of(&py_to_path_str(&args[0]), false)))
            }),
        ),
    );
    attrs.insert(
        "getenv".into(),
        v_func(
            "getenv",
            Rc::new(
                |args: &[Value], _k: &Kwargs| match py_environ_get(&py_arg_str(&args[0])) {
                    Some(v) => v_str_owned(&v),
                    None => args.get(1).cloned().unwrap_or(Value::None),
                },
            ),
        ),
    );
    attrs.insert(
        "putenv".into(),
        v_func(
            "putenv",
            Rc::new(|args: &[Value], _k: &Kwargs| {
                std::env::set_var(py_arg_str(&args[0]), py_arg_str(&args[1]));
                Value::None
            }),
        ),
    );
    attrs.insert(
        "unsetenv".into(),
        v_func(
            "unsetenv",
            Rc::new(|args: &[Value], _k: &Kwargs| {
                std::env::remove_var(py_arg_str(&args[0]));
                Value::None
            }),
        ),
    );
    attrs.insert(
        "urandom".into(),
        v_func(
            "urandom",
            Rc::new(|args: &[Value], _k: &Kwargs| {
                v_bytes(py_os_random_bytes(py_to_i64_value(&args[0]) as usize))
            }),
        ),
    );
    attrs.insert(
        "getpid".into(),
        v_func(
            "getpid",
            Rc::new(|_a: &[Value], _k: &Kwargs| v_int(std::process::id() as i64)),
        ),
    );
    // 💡 os.pathサブモジュールはbuiltin担当が別途登録する想定だが、属性としても持つ
    let mut path_attrs: HashMap<String, Value> = HashMap::new();
    py_register_os_path_module(&mut path_attrs);
    attrs.insert(
        "path".into(),
        Value::Module(Rc::new(RefCell::new(ModuleData {
            name: "os.path".to_string(),
            attrs: path_attrs,
        }))),
    );
}
pub fn py_register_os_path_module(attrs: &mut HashMap<String, Value>) {
    attrs.insert(
        "normpath".into(),
        v_func(
            "normpath",
            Rc::new(|args: &[Value], _k: &Kwargs| {
                v_str_owned(&py_norm_path(&py_to_path_str(&args[0])))
            }),
        ),
    );
    attrs.insert(
        "abspath".into(),
        v_func(
            "abspath",
            Rc::new(|args: &[Value], _k: &Kwargs| {
                v_str_owned(&py_abs_path(&py_to_path_str(&args[0])))
            }),
        ),
    );
    attrs.insert(
        "relpath".into(),
        v_func(
            "relpath",
            Rc::new(|args: &[Value], _k: &Kwargs| {
                let start = args
                    .get(1)
                    .map(py_to_path_str)
                    .unwrap_or_else(|| ".".into());
                v_str_owned(&py_rel_path(&py_to_path_str(&args[0]), &start))
            }),
        ),
    );
    attrs.insert(
        "commonpath".into(),
        v_func(
            "commonpath",
            Rc::new(|args: &[Value], _k: &Kwargs| {
                let paths: Vec<String> =
                    py_iter_items(&args[0]).iter().map(py_to_path_str).collect();
                v_str_owned(&py_common_path(&paths))
            }),
        ),
    );
    attrs.insert(
        "join".into(),
        v_func(
            "join",
            Rc::new(|args: &[Value], _k: &Kwargs| {
                let mut result = py_to_path_str(&args[0]);
                for a in &args[1..] {
                    result = py_path_join_str(&result, &py_to_path_str(a));
                }
                v_str_owned(&result)
            }),
        ),
    );
    attrs.insert(
        "dirname".into(),
        v_func(
            "dirname",
            Rc::new(|args: &[Value], _k: &Kwargs| {
                let p = py_to_path_str(&args[0]);
                let parent = py_path_parent(&p);
                if parent == "." && !p.contains(py_path_sep()) {
                    v_str("")
                } else {
                    v_str_owned(&parent)
                }
            }),
        ),
    );
    attrs.insert(
        "basename".into(),
        v_func(
            "basename",
            Rc::new(|args: &[Value], _k: &Kwargs| {
                v_str_owned(&py_path_name(&py_to_path_str(&args[0])))
            }),
        ),
    );
    attrs.insert(
        "split".into(),
        v_func(
            "split",
            Rc::new(|args: &[Value], _k: &Kwargs| {
                let p = py_to_path_str(&args[0]);
                let parent = py_path_parent(&p);
                let head = if parent == "." && !p.contains(py_path_sep()) {
                    String::new()
                } else {
                    parent
                };
                v_tuple(vec![v_str_owned(&head), v_str_owned(&py_path_name(&p))])
            }),
        ),
    );
    attrs.insert(
        "splitext".into(),
        v_func(
            "splitext",
            Rc::new(|args: &[Value], _k: &Kwargs| {
                let p = py_to_path_str(&args[0]);
                let suffix = py_path_suffix(&p);
                v_tuple(vec![
                    v_str_owned(&p[..p.len() - suffix.len()]),
                    v_str_owned(&suffix),
                ])
            }),
        ),
    );
    attrs.insert(
        "exists".into(),
        v_func(
            "exists",
            Rc::new(|args: &[Value], _k: &Kwargs| {
                Value::Bool(std::fs::metadata(py_to_path_str(&args[0])).is_ok())
            }),
        ),
    );
    attrs.insert(
        "isdir".into(),
        v_func(
            "isdir",
            Rc::new(|args: &[Value], _k: &Kwargs| {
                Value::Bool(
                    std::fs::metadata(py_to_path_str(&args[0]))
                        .map(|m| m.is_dir())
                        .unwrap_or(false),
                )
            }),
        ),
    );
    attrs.insert(
        "isfile".into(),
        v_func(
            "isfile",
            Rc::new(|args: &[Value], _k: &Kwargs| {
                Value::Bool(
                    std::fs::metadata(py_to_path_str(&args[0]))
                        .map(|m| m.is_file())
                        .unwrap_or(false),
                )
            }),
        ),
    );
    attrs.insert(
        "islink".into(),
        v_func(
            "islink",
            Rc::new(|args: &[Value], _k: &Kwargs| {
                Value::Bool(
                    std::fs::symlink_metadata(py_to_path_str(&args[0]))
                        .map(|m| m.file_type().is_symlink())
                        .unwrap_or(false),
                )
            }),
        ),
    );
    attrs.insert(
        "isabs".into(),
        v_func(
            "isabs",
            Rc::new(|args: &[Value], _k: &Kwargs| {
                Value::Bool(py_path_is_absolute(&py_to_path_str(&args[0])))
            }),
        ),
    );
    attrs.insert(
        "getsize".into(),
        v_func(
            "getsize",
            Rc::new(|args: &[Value], _k: &Kwargs| {
                v_int(py_stat_of(&py_to_path_str(&args[0]), true).size)
            }),
        ),
    );
    attrs.insert(
        "getmtime".into(),
        v_func(
            "getmtime",
            Rc::new(|args: &[Value], _k: &Kwargs| {
                Value::Float(py_stat_of(&py_to_path_str(&args[0]), true).mtime)
            }),
        ),
    );
    attrs.insert(
        "getatime".into(),
        v_func(
            "getatime",
            Rc::new(|args: &[Value], _k: &Kwargs| {
                Value::Float(py_stat_of(&py_to_path_str(&args[0]), true).atime)
            }),
        ),
    );
    attrs.insert(
        "getctime".into(),
        v_func(
            "getctime",
            Rc::new(|args: &[Value], _k: &Kwargs| {
                Value::Float(py_stat_of(&py_to_path_str(&args[0]), true).ctime)
            }),
        ),
    );
    attrs.insert(
        "samefile".into(),
        v_func(
            "samefile",
            Rc::new(|args: &[Value], _k: &Kwargs| {
                Value::Bool(py_same_file(
                    &py_to_path_str(&args[0]),
                    &py_to_path_str(&args[1]),
                ))
            }),
        ),
    );
    attrs.insert(
        "expanduser".into(),
        v_func(
            "expanduser",
            Rc::new(|args: &[Value], _k: &Kwargs| {
                v_str_owned(&py_expand_user(&py_to_path_str(&args[0])))
            }),
        ),
    );
    attrs.insert(
        "expandvars".into(),
        v_func(
            "expandvars",
            Rc::new(|args: &[Value], _k: &Kwargs| {
                let s = py_to_path_str(&args[0]);
                // 💡 $VAR / ${VAR} 展開
                let mut out = String::new();
                let chars: Vec<char> = s.chars().collect();
                let mut i = 0;
                while i < chars.len() {
                    if chars[i] == '$' && i + 1 < chars.len() {
                        if chars[i + 1] == '{' {
                            if let Some(end) = chars[i + 2..].iter().position(|&c| c == '}') {
                                let name: String = chars[i + 2..i + 2 + end].iter().collect();
                                out.push_str(
                                    &std::env::var(&name)
                                        .unwrap_or_else(|_| format!("${{{}}}", name)),
                                );
                                i += 3 + end;
                                continue;
                            }
                        } else if chars[i + 1].is_alphanumeric() || chars[i + 1] == '_' {
                            let mut j = i + 1;
                            while j < chars.len() && (chars[j].is_alphanumeric() || chars[j] == '_')
                            {
                                j += 1;
                            }
                            let name: String = chars[i + 1..j].iter().collect();
                            out.push_str(
                                &std::env::var(&name).unwrap_or_else(|_| format!("${}", name)),
                            );
                            i = j;
                            continue;
                        }
                    }
                    out.push(chars[i]);
                    i += 1;
                }
                v_str_owned(&out)
            }),
        ),
    );
    attrs.insert(
        "realpath".into(),
        v_func(
            "realpath",
            Rc::new(|args: &[Value], _k: &Kwargs| {
                v_str_owned(&py_path_resolve(&py_to_path_str(&args[0])))
            }),
        ),
    );
}
pub fn py_register_pathlib_module(attrs: &mut HashMap<String, Value>) {
    let path_fn = v_func(
        "Path",
        Rc::new(|args: &[Value], _kw: &Kwargs| {
            if args.is_empty() {
                return Value::Path(Rc::from("."));
            }
            let mut result = py_to_path_str(&args[0]);
            for a in &args[1..] {
                result = py_path_join_str(&result, &py_to_path_str(a));
            }
            Value::Path(Rc::from(result.as_str()))
        }),
    );
    attrs.insert("Path".into(), path_fn.clone());
    attrs.insert("PosixPath".into(), path_fn.clone());
    attrs.insert("PurePath".into(), path_fn.clone());
    attrs.insert("PurePosixPath".into(), path_fn.clone());
    attrs.insert("WindowsPath".into(), path_fn.clone());
    attrs.insert("PureWindowsPath".into(), path_fn);
}
pub fn py_register_io_module(attrs: &mut HashMap<String, Value>) {
    attrs.insert(
        "StringIO".into(),
        v_func(
            "StringIO",
            Rc::new(|args: &[Value], kw: &Kwargs| {
                let initial = args
                    .first()
                    .filter(|v| !v.is_none())
                    .map(py_arg_str)
                    .unwrap_or_default();
                let value = py_string_io(&initial);
                if let Value::File(f) = &value {
                    let mut fb = f.borrow_mut();
                    if let Some(v) = kw_get(kw, "newline") {
                        fb.newline = Some(if v.is_none() {
                            String::new()
                        } else {
                            py_arg_str(v)
                        });
                    }
                }
                value
            }),
        ),
    );
    attrs.insert(
        "BytesIO".into(),
        v_func(
            "BytesIO",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                let initial = args
                    .first()
                    .filter(|v| !v.is_none())
                    .map(py_arg_bytes)
                    .unwrap_or_default();
                py_bytes_io(&initial)
            }),
        ),
    );
    attrs.insert(
        "open".into(),
        v_func(
            "open",
            Rc::new(|args: &[Value], kw: &Kwargs| {
                let path = py_to_path_str(&args[0]);
                let mode = kw_get(kw, "mode")
                    .map(py_arg_str)
                    .or_else(|| args.get(1).map(py_arg_str))
                    .unwrap_or_else(|| "r".into());
                let encoding = kw_get(kw, "encoding")
                    .filter(|v| !v.is_none())
                    .map(py_arg_str)
                    .unwrap_or_default();
                let errors = kw_get(kw, "errors")
                    .filter(|v| !v.is_none())
                    .map(py_arg_str)
                    .unwrap_or_default();
                let newline = kw_get(kw, "newline").map(|v| {
                    if v.is_none() {
                        String::new()
                    } else {
                        py_arg_str(v)
                    }
                });
                py_open_file(&path, &mode, &encoding, &errors, newline)
            }),
        ),
    );
}
