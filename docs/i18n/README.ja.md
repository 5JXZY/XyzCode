<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../assets/logo-dark.png" />
  <source media="(prefers-color-scheme: light)" srcset="../assets/logo-light.png" />
  <img src="../assets/logo-light.png" alt="XyzCode Logo" width="88" />
</picture>

# XyzCode

### わずか **9.5 MB** の 100% 純 Rust ネイティブ AI 集中ワークベンチ —— Electron 不使用・Node 不使用・爆速軽量

**常駐バックグラウンド執事 · 集中承認コックピット (L2) · 6 段階思考強度カスタム · ワークスペース/フル権限切替 · 27 職種対応 · デスクトップ電子タマゴ相棒**

<p>
  <a href="../../README.md">English</a> ·
  <a href="./README.zh-CN.md">简体中文</a> ·
  <a href="./README.zh-TW.md">繁體中文</a> ·
  <strong>日本語</strong> ·
  <a href="./README.ko.md">한국어</a>
</p>

<p>
  <a href="https://github.com/ZackO2o/XyzCode/releases/latest"><img src="https://img.shields.io/badge/Release-v1.0.0-0D9488?style=flat-square" alt="v1.0.0" /></a>
  <img src="https://img.shields.io/badge/Binary-9.58%20MB%20Native-10B981?style=flat-square" alt="9.58 MB" />
  <img src="https://img.shields.io/badge/100%25-Pure%20Rust-DEA584?style=flat-square&logo=rust" alt="Pure Rust" />
  <img src="https://img.shields.io/badge/OS-Windows%20%7C%20macOS%20%7C%20Linux-3B82F6?style=flat-square" alt="Multi-OS" />
  <img src="https://img.shields.io/badge/Tests-94%2F94%20Pass%20(0%20Warnings)-16A34A?style=flat-square" alt="94/94" />
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/License-MIT-64748B?style=flat-square" alt="MIT" /></a>
</p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../assets/hero-main-dark.png" />
  <source media="(prefers-color-scheme: light)" srcset="../assets/hero-main-light.png" />
  <img src="../assets/hero-main-light.png" alt="XyzCode Native GPU Workbench" width="100%" />
</picture>

</div>

---

## 一目でわかるベンチマーク比較

| 項目 | **XyzCode v1.0 (100% Pure Rust)** | 一般的な Electron AI IDE | CLI 専用エージェント |
| :--- | :--- | :--- | :--- |
| **デスクトップ実行ファイル** | **9.58 MB**（CLI 込み ZIP **7.73 MB**） | 350 – 600 MB | 20 – 80 MB（GUI なし） |
| **外部ランタイム依存** | **ゼロ**（単一ネイティブバイナリ） | Chromium + Node.js | Node / Python |
| **アイドル時 CPU / DB 負荷** | **0 FPS 待機 · フレーム毎 SQLite 0 回** | 常時メモリ消費 | 端末ポーリング |
| **並列隔離と安全ネット** | **Git Worktree 隔離 + インライン Diff + 15秒マージ取消** | 手動ブランチ / 盲目適用 | 手動 `git reset` |
| **思考強度 & 権限選択** | **入力欄で 6 段階思考 + ワークスペース/フル権限/読取専用** | 深い設定画面 | CLI フラグのみ |
| **自動テスト & 警告** | **94 / 94 合格 · コンパイル警告 0 件** | プロジェクト依存 | プロジェクト依存 |

---

## 主なビジュアルハイライト

### 1. 集中承認コックピット (L2) —— 差分を確認して 1 秒承認、15 秒以内ならワンクリック取消
バックグラウンド執事が隔離 Git Worktree でテスト検証まで完了させ、簡潔な L2 カードを提出します。`D` キーで実際のコード差分をカード内に展開、`Y` でマージ承認、`R` で差し戻し再実行。マージ後も **15 秒間の安全ロールバックバー** で即座に元に戻せます。

<p align="center"><img src="../assets/cockpit-l2-diff-light.png" alt="Focus Cockpit L2 Diff" width="100%" /></p>

### 2. 27 職種ワークベンチ & デスクトップ電子タマゴ執事レーダー
開発だけでなく **AI 動画制作（キャラクター DNA 固定バイブル・Kling/Runway/Sora 向けプロンプト最適化・`.srt`/`.csv` 出力）** や法務レビューなど 27 職種に自動最適化。デスクトップ隅に常駐する 240 種の電子タマゴ相棒が、L2 承認待ちをリアルタイム通知します。

<table>
  <tr>
    <td width="50%"><img src="../assets/ai-video-studio.png" alt="AI 動画制作ワークベンチ" /></td>
    <td width="50%"><img src="../assets/floating-egg-radar.png" alt="電子タマゴ執事レーダー" /></td>
  </tr>
</table>

---

## クイックスタート

- **ダウンロード（5 プラットフォーム対応）**: [**GitHub Releases**](https://github.com/ZackO2o/XyzCode/releases/latest) から Windows x64 / macOS (Apple Silicon & Intel) / Linux (x64 & ARM64) 版を取得できます。
- **ソースからビルド**:
  ```bash
  git clone https://github.com/ZackO2o/XyzCode.git && cd XyzCode
  RUSTFLAGS="-D warnings" cargo test --workspace
  cargo build --release --bin xyzcode-studio --bin xyzcode
  ```
- ライセンス: [MIT License](../../LICENSE) · 詳細ビルド手順: [BUILDING.md](../../BUILDING.md)
