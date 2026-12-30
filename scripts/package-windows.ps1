param(
    [string]$Version = "v3.5.0",
    [string]$Target = "",
    [switch]$SkipBuild
)

$ErrorActionPreference = "Stop"
$RepoRoot = Split-Path -Parent $PSScriptRoot
Set-Location $RepoRoot

if (-not $SkipBuild) {
    $env:RUSTFLAGS = "-D warnings"
    if ([string]::IsNullOrWhiteSpace($Target)) {
        cargo build --release --bin xyzcode-studio --bin xyzcode
    } else {
        cargo build --release --target $Target --bin xyzcode-studio --bin xyzcode
    }
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
}

$BinDir = if ([string]::IsNullOrWhiteSpace($Target)) {
    Join-Path $RepoRoot "target\release"
} else {
    Join-Path $RepoRoot "target\$Target\release"
}
$StudioExe = Join-Path $BinDir "xyzcode-studio.exe"
$CliExe = Join-Path $BinDir "xyzcode.exe"

if (-not (Test-Path $StudioExe)) { throw "Missing binary: $StudioExe" }
if (-not (Test-Path $CliExe)) { throw "Missing binary: $CliExe" }

$DistDir = Join-Path $RepoRoot "dist"
$StageDir = Join-Path $DistDir "XyzCode-$Version-windows-x64"
$ZipPath = Join-Path $DistDir "XyzCode-$Version-windows-x64.zip"

New-Item -ItemType Directory -Force -Path $DistDir | Out-Null
if (Test-Path $StageDir) { Remove-Item -Recurse -Force $StageDir }
if (Test-Path $ZipPath) { Remove-Item -Force $ZipPath }
New-Item -ItemType Directory -Force -Path $StageDir | Out-Null

Copy-Item $StudioExe $StageDir
Copy-Item $CliExe $StageDir

$Readme = @"
XyzCode $Version (Windows x64 — 100% Pure Rust Portable Release)
=================================================================

包含文件：
- xyzcode-studio.exe : 桌面图形工作台（直接双击运行，无需安装环境）
- xyzcode.exe        : 命令行 CLI 工具（支持 run / chat / bank / memory / review / doctor）

快速开始：
1. 解压到任意目录后双击 xyzcode-studio.exe 即可启动。
2. 首次启动会自动探测本机环境变量 API Key 与已安装的 CLI 驱动；也可直接在主界面快捷填入 API Key 或切换 Ollama 本地离线模型。
3. 数据默认隔离保存在 %USERPROFILE%\.focusdeck-studio-rs\，可通过环境变量 XYZCODE_STATE_DIR 自定义路径。
"@
Set-Content -Path (Join-Path $StageDir "README.txt") -Value $Readme -Encoding UTF8

Compress-Archive -Path "$StageDir\*" -DestinationPath $ZipPath -CompressionLevel Optimal
Remove-Item -Recurse -Force $StageDir

$Hash = (Get-FileHash -Algorithm SHA256 $ZipPath).Hash.ToLower()
$SumLine = "$Hash  $(Split-Path -Leaf $ZipPath)"
Set-Content -Path (Join-Path $DistDir "SHA256SUMS-windows-x64.txt") -Value $SumLine -Encoding ASCII

$SizeMb = [math]::Round((Get-Item $ZipPath).Length / 1MB, 2)
Write-Output "PACKAGED: $ZipPath ($SizeMb MB)"
Write-Output "SHA256:   $Hash"
