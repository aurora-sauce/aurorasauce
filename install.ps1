# 📌 Aurora Sauce Language（asl）ワンラインインストーラー（Windows PowerShell）
# 💡 GitHub Release から単体バイナリを取得し、SHA256SUMS を検証してから配置します。
#
# 使い方:
#   irm https://raw.githubusercontent.com/aurora-sauce/aurorasauce/main/install.ps1 | iex
#   & ([scriptblock]::Create((irm https://raw.githubusercontent.com/aurora-sauce/aurorasauce/main/install.ps1))) -Runtime rust
param(
    [ValidateSet("go", "rust")]
    [string]$Runtime = $(if ($env:ASL_RUNTIME) { $env:ASL_RUNTIME } else { "go" }),
    [string]$Version = $(if ($env:ASL_VERSION) { $env:ASL_VERSION } else { "latest" }),
    [string]$InstallDir = $(if ($env:ASL_INSTALL_DIR) { $env:ASL_INSTALL_DIR } else { Join-Path $env:LOCALAPPDATA "Programs\asl\bin" }),
    [string]$Repo = $(if ($env:ASL_REPO) { $env:ASL_REPO } else { "aurora-sauce/aurorasauce" }),
    [string]$BaseUrl = $(if ($env:ASL_BASE_URL) { $env:ASL_BASE_URL } else { "" }),
    [switch]$NoPath,
    [switch]$DryRun,
    [switch]$Uninstall,
    [switch]$Help
)

$ErrorActionPreference = "Stop"

if ($Help) {
    @"
🍅 Aurora Sauce Language（asl）インストーラー（Windows PowerShell）

オプション:
  -Runtime <go|rust>     導入する単体バイナリ（既定: go / ASL_RUNTIME）
  -Version <latest|vX.Y> 導入する版（既定: latest / ASL_VERSION）
  -InstallDir <DIR>      配置先ディレクトリ（ASL_INSTALL_DIR）
  -Repo <OWNER/REPO>     配布元リポジトリ（ASL_REPO）
  -BaseUrl <URL>         ダウンロード元のベース URL（ASL_BASE_URL）
  -NoPath                ユーザー PATH を変更しない
  -DryRun                ダウンロードせず確認内容だけ表示する
  -Uninstall             配置済みの asl.exe を削除する
  -Help                  このヘルプを表示する
"@
    exit 0
}

# ⚙️ PowerShell 5.1 環境でも TLS 1.2 で GitHub へ接続できるようにする
try {
    [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12
} catch {
    # PowerShell 7+ では既定で有効なため無視する
}

$BinName = "asl.exe"
$TargetPath = Join-Path $InstallDir $BinName

if ($Uninstall) {
    if (-not (Test-Path -LiteralPath $TargetPath)) {
        Write-Error "❌ 削除対象が見つかりません: $TargetPath"
        exit 1
    }
    if ($DryRun) {
        Write-Output "🔍 [dry-run] 削除予定: $TargetPath"
        exit 0
    }
    Remove-Item -LiteralPath $TargetPath -Force
    $OldPath = "$TargetPath.old"
    if (Test-Path -LiteralPath $OldPath) {
        Remove-Item -LiteralPath $OldPath -Force -ErrorAction SilentlyContinue
    }
    Write-Output "🗑️  $TargetPath を削除しました。"
    exit 0
}

# 💡 アーキテクチャを検出する（現在配布は windows-amd64.exe）
$ArchRaw = if ($env:PROCESSOR_ARCHITEW6432) { $env:PROCESSOR_ARCHITEW6432 } else { $env:PROCESSOR_ARCHITECTURE }
if ($ArchRaw -eq "ARM64") {
    Write-Output "⚠️  ARM64 ネイティブ版は未配布のため、windows-amd64 版（エミュレーション動作）を使用します。"
} elseif ($ArchRaw -ne "AMD64" -and $ArchRaw -ne "x64") {
    Write-Error "❌ 未対応のアーキテクチャです: $ArchRaw（PyPI 版を検討してください: python -m pip install aurora-sauce-language）"
    exit 1
}

$Asset = "asl-$Runtime-windows-amd64.exe"

if ($BaseUrl) {
    $DownloadBase = $BaseUrl.TrimEnd("/")
} elseif ($Version -eq "latest") {
    $DownloadBase = "https://github.com/$Repo/releases/latest/download"
} else {
    $Tag = if ($Version.StartsWith("v")) { $Version } else { "v$Version" }
    if ($Tag -notmatch '^v[0-9]+\.[0-9]+\.[0-9]+([.-][0-9A-Za-z.]+)?$') {
        Write-Error "❌ 不正なバージョン形式です: $Version（latest または vX.Y.Z を指定してください）"
        exit 1
    }
    $DownloadBase = "https://github.com/$Repo/releases/download/$Tag"
}

$AssetUrl = "$DownloadBase/$Asset"
$SumsUrl = "$DownloadBase/SHA256SUMS"

if ($DryRun) {
    Write-Output "🔍 [dry-run] ランタイム: $Runtime"
    Write-Output "🔍 [dry-run] バイナリ URL: $AssetUrl"
    Write-Output "🔍 [dry-run] 検証ファイル URL: $SumsUrl"
    Write-Output "🔍 [dry-run] 配置先: $TargetPath"
    exit 0
}

$TempDir = Join-Path ([System.IO.Path]::GetTempPath()) ("asl-install-" + [System.Guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Path $TempDir -Force | Out-Null

try {
    $TempSums = Join-Path $TempDir "SHA256SUMS"
    $TempBin = Join-Path $TempDir $Asset

    Write-Output "📦 Aurora Sauce Language（$Runtime 版 / windows-amd64）を取得しています..."
    Invoke-WebRequest -Uri $SumsUrl -OutFile $TempSums -UseBasicParsing

    # 💡 SHA256SUMS から対象アセットのハッシュを探して照合する
    $ExpectedHash = $null
    foreach ($Line in (Get-Content -LiteralPath $TempSums -Encoding UTF8)) {
        if ($Line -match '^\s*([0-9a-fA-F]{64})\s+\*?(\S+)\s*$') {
            if ($Matches[2] -eq $Asset) {
                $ExpectedHash = $Matches[1].ToLowerInvariant()
                break
            }
        }
    }
    if (-not $ExpectedHash) {
        throw "SHA256SUMS に有効な $Asset のエントリが見つかりませんでした。"
    }

    Invoke-WebRequest -Uri $AssetUrl -OutFile $TempBin -UseBasicParsing
    $ActualHash = (Get-FileHash -LiteralPath $TempBin -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($ActualHash -ne $ExpectedHash) {
        throw "SHA-256 の検証に失敗しました（期待: $ExpectedHash / 実際: $ActualHash）。"
    }
    Write-Output "🔒 SHA-256 検証に成功しました。"

    if (-not (Test-Path -LiteralPath $InstallDir)) {
        New-Item -ItemType Directory -Path $InstallDir -Force | Out-Null
    }

    # 💡 実行中の既存バイナリも安全に差し替えられるよう .old へ退避する
    $BackupPath = "$TargetPath.old"
    if (Test-Path -LiteralPath $BackupPath) {
        Remove-Item -LiteralPath $BackupPath -Force -ErrorAction SilentlyContinue
    }
    $StagedPath = Join-Path $InstallDir (".$BinName.tmp." + [System.Guid]::NewGuid().ToString("N"))
    Copy-Item -LiteralPath $TempBin -Destination $StagedPath -Force

    if (Test-Path -LiteralPath $TargetPath) {
        Move-Item -LiteralPath $TargetPath -Destination $BackupPath -Force
        try {
            Move-Item -LiteralPath $StagedPath -Destination $TargetPath -Force
        } catch {
            Move-Item -LiteralPath $BackupPath -Destination $TargetPath -Force -ErrorAction SilentlyContinue
            if (Test-Path -LiteralPath $StagedPath) {
                Remove-Item -LiteralPath $StagedPath -Force -ErrorAction SilentlyContinue
            }
            throw
        }
    } else {
        Move-Item -LiteralPath $StagedPath -Destination $TargetPath -Force
    }

    # 💡 ユーザー環境変数 PATH に未登録なら追記する
    if (-not $NoPath) {
        $UserPath = [Environment]::GetEnvironmentVariable("Path", "User")
        $Entries = @()
        if ($UserPath) {
            $Entries = $UserPath.Split(";") | Where-Object { $_ -ne "" }
        }
        $NormalizedTarget = $InstallDir.TrimEnd("\")
        $AlreadyInPath = $Entries | Where-Object { $_.TrimEnd("\") -ieq $NormalizedTarget }
        if (-not $AlreadyInPath) {
            $NewUserPath = (@($Entries) + $InstallDir) -join ";"
            [Environment]::SetEnvironmentVariable("Path", $NewUserPath, "User")
            Write-Output "🛤️  ユーザー PATH に $InstallDir を追加しました（新しいターミナルで反映されます）。"
        }
    }

    $InstalledVersion = & $TargetPath --version 2>$null
    if (-not $InstalledVersion) {
        $InstalledVersion = "asl"
    }
    Write-Output "✅ インストール完了: $InstalledVersion -> $TargetPath"
} catch {
    Write-Error "❌ インストールに失敗しました: $_"
    exit 1
} finally {
    if (Test-Path -LiteralPath $TempDir) {
        Remove-Item -LiteralPath $TempDir -Recurse -Force -ErrorAction SilentlyContinue
    }
}
