# XyzCode 跨平台编译与发版指南 (Windows / macOS / Linux)

XyzCode 为 **100% 纯 Rust 原生桌面与 CLI 工作台**（零 Electron / 零 Node / 零 Python 运行时依赖），原生支持以下 **5 大系统平台**：

| 平台 | 架构 | 产物格式 | 构建方式 |
|---|---|---|---|
| **Windows** | `x86_64` | `XyzCode-v1.0.0-windows-x64.zip` | 本机 `./scripts/package-windows.ps1` 或 GitHub Actions |
| **macOS Apple Silicon (M1–M4)** | `arm64` | `XyzCode-v1.0.0-macos-arm64.dmg` (`XyzCode.app`) | Mac 本机 `bash ./scripts/package-macos.sh` 或 GitHub Actions |
| **macOS Intel** | `x64` | `XyzCode-v1.0.0-macos-x64.dmg` (`XyzCode.app`) | Mac 本机或 GitHub Actions |
| **Linux x64** | `x86_64` | `XyzCode-v1.0.0-linux-x64.tar.gz` (含 `.desktop` 与 `install.sh`) | Linux 本机 `bash ./scripts/package-linux.sh` 或 GitHub Actions |
| **Linux ARM64** | `arm64` | `XyzCode-v1.0.0-linux-arm64.tar.gz` | Linux ARM64 本机或 GitHub Actions |

---

## 方式一：全自动云端一次编出全部 5 个系统版本（推荐）

仓库已内置 [`.github/workflows/release.yml`](.github/workflows/release.yml)：

1. 将本地仓库推送到你的 GitHub 仓库：
   ```bash
   git remote add origin <你的仓库地址>
   git push -u origin main
   ```
2. 推送版本标签即可自动触发 5 端原生矩阵构建、全量测试与 GitHub Release 自动发布：
   ```bash
   git tag v1.0.0
   git push origin v1.0.0
   ```
   （也可在 GitHub 网页端 **Actions → Build & Release Multi-OS → Run workflow** 一键手动构建并下载全部 5 端安装包与 `SHA256SUMS.txt`。）

---

## 方式二：各系统本机一键编译打包

### Windows x64（PowerShell）
```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\package-windows.ps1 -Version v1.0.0
# 输出：dist\XyzCode-v1.0.0-windows-x64.zip
```

### macOS（Apple Silicon & Intel）
```bash
# 当前本机架构
bash ./scripts/package-macos.sh v1.0.0

# 在 Apple Silicon Mac 上额外编出 Intel 版
rustup target add x86_64-apple-darwin
bash ./scripts/package-macos.sh v1.0.0 x86_64-apple-darwin x64
```

### Linux（Ubuntu / Debian / Fedora / Arch）
```bash
# 安装系统原生图形开发库（Ubuntu/Debian 示例）
sudo apt-get install -y libgtk-3-dev libxcb-render0-dev libxcb-shape0-dev \
  libxcb-xfixes0-dev libxkbcommon-dev libgl1-mesa-dev pkg-config

bash ./scripts/package-linux.sh v1.0.0
# 输出：dist/XyzCode-v1.0.0-linux-x64.tar.gz（解压后运行 ./install.sh 安装桌面图标与 CLI）
```
