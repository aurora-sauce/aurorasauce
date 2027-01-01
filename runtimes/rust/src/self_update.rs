// 📌 asl-rust 自己更新（self-update）のネイティブ実装
// 💡 外部クレートを使わず、標準ライブラリと既存 SHA-256（hashx）および
// OS 標準の curl（Windows 予備: PowerShell）で検証付き更新を行う。

use crate::*;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::rc::Rc;

const DEFAULT_REPO: &str = "aurora-sauce/aurorasauce";
const DEFAULT_RELEASE_API_URL: &str =
    "https://api.github.com/repos/aurora-sauce/aurorasauce/releases/latest";
const DEFAULT_RELEASE_BASE_URL: &str =
    "https://github.com/aurora-sauce/aurorasauce/releases/download";

// 💡 モジュール初期化（main.rs の asl_init_all から呼ぶ）
pub fn asl_init_self_update() {
    let func = Value::Func(Rc::new(FuncData {
        name: Rc::from("run_self_update"),
        func: Rc::new(|args, kwargs| {
            let check = if let Some(v) = kw_get(kwargs, "check") {
                py_truthy(v)
            } else if !args.is_empty() {
                py_truthy(&args[0])
            } else {
                false
            };
            let runtime_name = if let Some(v) = kw_get(kwargs, "runtime") {
                if v.is_none() {
                    None
                } else {
                    Some(py_str(v))
                }
            } else if args.len() >= 2 && !args[1].is_none() {
                Some(py_str(&args[1]))
            } else {
                None
            };
            v_int(asl_self_update(check, runtime_name.as_deref()) as i64)
        }),
    }));
    g_set("self_update.run_self_update", func);
}

// 💡 "v2.71.0" のような版表記を比較用タプルへ変換する
pub fn parse_semver(raw: &str) -> Option<(u64, u64, u64)> {
    let trimmed = raw.trim().strip_prefix('v').unwrap_or(raw.trim());
    let core = trimmed.split(['-', '+']).next().unwrap_or(trimmed);
    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts.next()?.parse::<u64>().ok()?;
    let patch = parts.next()?.parse::<u64>().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some((major, minor, patch))
}

// 💡 latest が current より新しい版かを判定する
pub fn is_newer_version(latest: &str, current: &str) -> bool {
    match (parse_semver(latest), parse_semver(current)) {
        (Some(lt), Some(ct)) => lt > ct,
        _ => latest.trim().trim_start_matches('v') != current.trim().trim_start_matches('v'),
    }
}

// 💡 OS / アーキテクチャとランタイム種別から配布アセット名を返す
pub fn binary_asset_name(runtime_name: &str, os: &str, arch: &str) -> Result<String, String> {
    if runtime_name != "go" && runtime_name != "rust" {
        return Err(format!(
            "未対応のランタイムです: {}（go または rust を指定してください）",
            runtime_name
        ));
    }
    let norm_os = match os {
        "linux" => "linux",
        "macos" | "darwin" => "darwin",
        "windows" => "windows",
        _ => return Err(format!("未対応の OS です: {}", os)),
    };
    let norm_arch = match arch {
        "x86_64" | "amd64" => "amd64",
        "aarch64" | "arm64" => "arm64",
        _ => return Err(format!("未対応のアーキテクチャです: {}", arch)),
    };
    let key = format!("{}-{}", norm_os, norm_arch);
    match key.as_str() {
        "linux-amd64" | "linux-arm64" | "darwin-arm64" => {
            Ok(format!("asl-{}-{}", runtime_name, key))
        }
        "windows-amd64" => Ok(format!("asl-{}-windows-amd64.exe", runtime_name)),
        _ => Err(format!(
            "{}/{} 向けの単体バイナリは現在配布していません（PyPI 版を検討してください: python -m pip install -U aurora-sauce-language）",
            norm_os, norm_arch
        )),
    }
}

// 💡 SHA256SUMS から対象アセットのハッシュを取り出す
pub fn find_checksum(sums_text: &str, asset: &str) -> Option<String> {
    for line in sums_text.lines() {
        let mut fields = line.split_whitespace();
        let hash = fields.next()?.to_ascii_lowercase();
        let raw_name = fields.next()?;
        let name = raw_name.strip_prefix('*').unwrap_or(raw_name);
        if hash.len() == 64 && hash.chars().all(|c| c.is_ascii_hexdigit()) && name == asset {
            return Some(hash);
        }
    }
    None
}

// 💡 GitHub Releases JSON から tag_name を取り出す（外部クレート不要）
pub fn extract_tag_name(json_text: &str) -> Option<String> {
    let parsed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        jsonx::py_json_loads(json_text)
    }))
    .ok()?;
    let tag = py_dict_get(&parsed, &v_str("tag_name"))?;
    if let Value::Str(s) = tag {
        let trimmed = s.trim().to_string();
        if !trimmed.is_empty() {
            return Some(trimmed);
        }
    }
    None
}

// 💡 SHA-256 を小文字 16 進文字列で返す（既存 hashx::py_sha256_family を再利用）
pub fn sha256_hex(data: &[u8]) -> String {
    let digest = hashx::py_sha256_family(data, false);
    let mut out = String::with_capacity(digest.len() * 2);
    for b in digest {
        out.push_str(&format!("{:02x}", b));
    }
    out
}

fn current_version() -> String {
    let v = g_get("init.__version__");
    if v.is_none() {
        "0.0.0".to_string()
    } else {
        py_str(&v)
    }
}

fn release_api_url() -> String {
    std::env::var("ASL_RELEASE_API_URL")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| DEFAULT_RELEASE_API_URL.to_string())
}

fn release_base_url() -> String {
    std::env::var("ASL_RELEASE_BASE_URL")
        .ok()
        .map(|s| s.trim().trim_end_matches('/').to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| DEFAULT_RELEASE_BASE_URL.to_string())
}

// 💡 OS 標準 curl（失敗時 Windows は PowerShell）で URL からファイルへ保存する
fn download_to_file(url: &str, dest: &Path, accept: Option<&str>) -> Result<(), String> {
    let version = current_version();
    let mut cmd = Command::new("curl");
    cmd.args(["-fsSL", "--max-time", "60", "--retry", "2"])
        .args(["-A", &format!("asl-self-update/{}", version)]);
    if let Some(hdr) = accept {
        cmd.args(["-H", &format!("Accept: {}", hdr)]);
    }
    cmd.args(["-o", &dest.to_string_lossy(), url]);

    match cmd.output() {
        Ok(output) if output.status.success() => return Ok(()),
        Ok(output) => {
            let err_text = String::from_utf8_lossy(&output.stderr).trim().to_string();
            if !cfg!(windows) {
                return Err(if err_text.is_empty() {
                    format!("ダウンロードに失敗しました（{}）", url)
                } else {
                    format!("ダウンロードに失敗しました（{}）", err_text)
                });
            }
        }
        Err(e) => {
            if !cfg!(windows) {
                return Err(format!("curl を実行できません（{}）", e));
            }
        }
    }

    // 💡 Windows 環境で curl が利用できない場合は PowerShell へフォールバックする
    let escaped_url = url.replace('\'', "''");
    let escaped_dest = dest.to_string_lossy().replace('\'', "''");
    let ps_script = format!(
        "[Net.ServicePointManager]::SecurityProtocol = \
         [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12; \
         Invoke-WebRequest -Uri '{}' -OutFile '{}' -UseBasicParsing",
        escaped_url, escaped_dest
    );
    let output = Command::new("powershell")
        .args(["-NoProfile", "-Command", &ps_script])
        .output()
        .map_err(|e| format!("PowerShell でのダウンロードに失敗しました（{}）", e))?;
    if !output.status.success() {
        let err_text = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(if err_text.is_empty() {
            format!("ダウンロードに失敗しました（{}）", url)
        } else {
            format!("ダウンロードに失敗しました（{}）", err_text)
        });
    }
    Ok(())
}

// 💡 検証済みバイナリで target_path を安全に差し替える（Windows は .old 退避）
pub fn replace_executable(
    target_path: &Path,
    new_data: &[u8],
    expected_sha: &str,
    is_windows: bool,
) -> Result<(), String> {
    let actual_sha = sha256_hex(new_data);
    if actual_sha != expected_sha.to_ascii_lowercase() {
        return Err(format!(
            "SHA-256 の検証に失敗しました（期待: {} / 実際: {}）",
            expected_sha, actual_sha
        ));
    }

    let parent = target_path
        .parent()
        .ok_or_else(|| "配置先ディレクトリを特定できません".to_string())?;
    let staged_name = format!(
        ".asl-update-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    );
    let staged_path = parent.join(staged_name);

    if let Err(e) = fs::write(&staged_path, new_data) {
        return Err(format!(
            "一時ファイルを作成できません（{}）。配置先の書込み権限を確認してください",
            e
        ));
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = fs::metadata(target_path)
            .map(|m| {
                let perm = m.permissions().mode() & 0o777;
                if perm & 0o111 == 0 {
                    0o755
                } else {
                    perm
                }
            })
            .unwrap_or(0o755);
        if let Err(e) = fs::set_permissions(&staged_path, fs::Permissions::from_mode(mode)) {
            let _ = fs::remove_file(&staged_path);
            return Err(format!("実行権限の設定に失敗しました: {}", e));
        }
    }

    if is_windows {
        let backup_path = PathBuf::from(format!("{}.old", target_path.display()));
        let _ = fs::remove_file(&backup_path);
        if target_path.exists() {
            if let Err(e) = fs::rename(target_path, &backup_path) {
                let _ = fs::remove_file(&staged_path);
                return Err(format!("既存バイナリの退避に失敗しました: {}", e));
            }
            if let Err(e) = fs::rename(&staged_path, target_path) {
                let _ = fs::rename(&backup_path, target_path);
                let _ = fs::remove_file(&staged_path);
                return Err(format!("新しいバイナリの配置に失敗しました: {}", e));
            }
        } else if let Err(e) = fs::rename(&staged_path, target_path) {
            let _ = fs::remove_file(&staged_path);
            return Err(format!("新しいバイナリの配置に失敗しました: {}", e));
        }
        return Ok(());
    }

    if let Err(e) = fs::rename(&staged_path, target_path) {
        let _ = fs::remove_file(&staged_path);
        return Err(format!("バイナリの差し替えに失敗しました: {}", e));
    }
    Ok(())
}

fn fetch_latest_tag(api_url: &str, temp_dir: &Path) -> Result<String, String> {
    let json_path = temp_dir.join("release.json");
    download_to_file(api_url, &json_path, Some("application/vnd.github+json"))?;
    let body = fs::read_to_string(&json_path)
        .map_err(|e| format!("最新バージョンの応答を読み取れませんでした（{}）", e))?;
    extract_tag_name(&body)
        .ok_or_else(|| "最新バージョンの情報（tag_name）が見つかりません".to_string())
}

// 💡 自己更新の本体（終了コードを返す）
pub fn asl_self_update(check: bool, runtime_name: Option<&str>) -> i32 {
    let current = current_version();
    let target_runtime = runtime_name.unwrap_or("rust");
    let switching_runtime = target_runtime != "rust";

    let temp_dir = std::env::temp_dir().join(format!(
        "asl-self-update-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    if let Err(e) = fs::create_dir_all(&temp_dir) {
        py_write_stderr(&format!("❌ 一時フォルダを作成できません: {}\n", e));
        return 1;
    }

    let code = (|| -> Result<i32, String> {
        let latest_tag = fetch_latest_tag(&release_api_url(), &temp_dir)
            .map_err(|e| format!("最新バージョンの確認に失敗しました（{}）", e))?;
        let latest_version = latest_tag.strip_prefix('v').unwrap_or(&latest_tag);
        let has_newer = is_newer_version(&latest_tag, &current);

        if !has_newer && !switching_runtime {
            py_write_stdout(&format!(
                "✅ すでに最新版です（asl {} / rust 版）\n",
                current
            ));
            return Ok(0);
        }

        if has_newer {
            py_write_stdout(&format!(
                "🆕 新しいバージョンが利用可能です: asl {} → {}\n",
                current, latest_version
            ));
        } else {
            py_write_stdout(&format!(
                "🔄 ランタイムを切り替えます: rust 版 → {} 版（{}）\n",
                target_runtime, latest_version
            ));
        }

        if check {
            if target_runtime != "rust" {
                py_write_stdout(&format!(
                    "更新するには次を実行してください: asl self-update --runtime {}\n",
                    target_runtime
                ));
            } else {
                py_write_stdout("更新するには次を実行してください: asl self-update\n");
            }
            return Ok(0);
        }

        let asset =
            binary_asset_name(target_runtime, std::env::consts::OS, std::env::consts::ARCH)?;
        let exe_path = std::env::current_exe()
            .and_then(|p| fs::canonicalize(&p).or(Ok(p)))
            .map_err(|e| format!("実行ファイルの場所を取得できません: {}", e))?;

        let base_url = release_base_url();
        let sums_url = format!("{}/{}/SHA256SUMS", base_url, latest_tag);
        let asset_url = format!("{}/{}/{}", base_url, latest_tag, asset);

        let sums_path = temp_dir.join("SHA256SUMS");
        let bin_path = temp_dir.join(&asset);

        py_write_stdout(&format!("📦 {} を取得しています...\n", asset));
        download_to_file(&sums_url, &sums_path, None)
            .map_err(|e| format!("SHA256SUMS の取得に失敗しました（{}）", e))?;
        let sums_text = fs::read_to_string(&sums_path)
            .map_err(|e| format!("SHA256SUMS を読み取れません: {}", e))?;
        let expected_sha = find_checksum(&sums_text, &asset)
            .ok_or_else(|| format!("SHA256SUMS に {} のエントリが見つかりません。", asset))?;

        download_to_file(&asset_url, &bin_path, None)
            .map_err(|e| format!("バイナリの取得に失敗しました（{}）", e))?;
        let bin_bytes =
            fs::read(&bin_path).map_err(|e| format!("バイナリを読み取れません: {}", e))?;

        replace_executable(&exe_path, &bin_bytes, &expected_sha, cfg!(windows))?;

        py_write_stdout("🔒 SHA-256 検証に成功しました。\n");
        py_write_stdout(&format!(
            "✅ 更新完了: asl {}（{} 版）-> {}\n",
            latest_version,
            target_runtime,
            exe_path.display()
        ));
        if cfg!(windows) {
            py_write_stdout(&format!(
                "💡 旧バイナリは {}.old に退避しています（次回更新時に整理されます）。\n",
                exe_path.display()
            ));
        }
        Ok(0)
    })();

    let _ = fs::remove_dir_all(&temp_dir);
    match code {
        Ok(c) => c,
        Err(msg) => {
            py_write_stderr(&format!("❌ {}\n", msg));
            let _ = DEFAULT_REPO;
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semver_comparison() {
        assert!(is_newer_version("v2.72.0", "2.71.0"));
        assert!(is_newer_version("3.0.0", "2.99.9"));
        assert!(!is_newer_version("v2.71.0", "2.71.0"));
        assert!(!is_newer_version("v2.70.9", "2.71.0"));
    }

    #[test]
    fn asset_name_mapping() {
        assert_eq!(
            binary_asset_name("rust", "linux", "x86_64").unwrap(),
            "asl-rust-linux-amd64"
        );
        assert_eq!(
            binary_asset_name("go", "macos", "aarch64").unwrap(),
            "asl-go-darwin-arm64"
        );
        assert_eq!(
            binary_asset_name("rust", "windows", "x86_64").unwrap(),
            "asl-rust-windows-amd64.exe"
        );
        assert!(binary_asset_name("rust", "macos", "x86_64").is_err());
    }

    #[test]
    fn checksum_lookup() {
        let hash = "03c27b853675aa3aba9a86c1987e89a8f3e6314615fe6f6a1420da374d283e1e";
        let text = format!(
            "{}  asl-rust-linux-amd64\n{} *asl-go-linux-amd64\n",
            hash, hash
        );
        assert_eq!(
            find_checksum(&text, "asl-rust-linux-amd64"),
            Some(hash.to_string())
        );
        assert_eq!(
            find_checksum(&text, "asl-go-linux-amd64"),
            Some(hash.to_string())
        );
        assert_eq!(find_checksum(&text, "missing"), None);
    }

    #[test]
    fn tag_name_extraction() {
        assert_eq!(
            extract_tag_name(r#"{"tag_name":"v2.72.0","name":"v2.72.0"}"#),
            Some("v2.72.0".to_string())
        );
        assert_eq!(extract_tag_name(r#"{"name":"no-tag"}"#), None);
    }

    #[test]
    fn replace_executable_verifies_hash_and_swaps() {
        let dir = std::env::temp_dir().join(format!("asl-su-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let target = dir.join("asl");
        fs::write(&target, b"old-binary").unwrap();

        let new_bin = b"new-binary";
        let wrong_sha = "0".repeat(64);
        assert!(replace_executable(&target, new_bin, &wrong_sha, false).is_err());
        assert_eq!(fs::read(&target).unwrap(), b"old-binary");

        let good_sha = sha256_hex(new_bin);
        replace_executable(&target, new_bin, &good_sha, false).unwrap();
        assert_eq!(fs::read(&target).unwrap(), new_bin);

        // 💡 Windows 方式（.old 退避）の動作確認
        let win_target = dir.join("asl.exe");
        fs::write(&win_target, b"old-exe").unwrap();
        let next_bin = b"new-exe";
        replace_executable(&win_target, next_bin, &sha256_hex(next_bin), true).unwrap();
        assert_eq!(fs::read(&win_target).unwrap(), next_bin);
        assert_eq!(fs::read(dir.join("asl.exe.old")).unwrap(), b"old-exe");

        let _ = fs::remove_dir_all(&dir);
    }
}
