<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../assets/logo-dark.png" />
  <source media="(prefers-color-scheme: light)" srcset="../assets/logo-light.png" />
  <img src="../assets/logo-light.png" alt="XyzCode Logo" width="88" />
</picture>

# XyzCode

### 僅 **9.5 MB** 的 100% 純 Rust 原生 AI 專注工作台 —— 零 Electron、零 Node、零卡頓

**後台常駐管家 · 專注拍板台 (L2) · 6 檔自訂思考強度 · 工作區/完全權限直選 · 27 種職業工作台 · 桌面懸浮數碼蛋**

<p>
  <a href="../../README.md">English</a> ·
  <a href="./README.zh-CN.md">简体中文</a> ·
  <strong>繁體中文</strong> ·
  <a href="./README.ja.md">日本語</a> ·
  <a href="./README.ko.md">한국어</a>
</p>

<p>
  <a href="https://github.com/ZackO2o/XyzCode/releases/latest"><img src="https://img.shields.io/badge/版本-v1.0.0-0D9488?style=flat-square" alt="v1.0.0" /></a>
  <img src="https://img.shields.io/badge/單檔體積-9.58%20MB-10B981?style=flat-square" alt="9.58 MB" />
  <img src="https://img.shields.io/badge/100%25-純%20Rust%20原創-DEA584?style=flat-square&logo=rust" alt="純 Rust" />
  <img src="https://img.shields.io/badge/平台-Windows%20%7C%20macOS%20%7C%20Linux-3B82F6?style=flat-square" alt="多平台" />
  <img src="https://img.shields.io/badge/實機測試-94%2F94%20通過%20(0%20警告)-16A34A?style=flat-square" alt="94/94" />
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/授權-MIT-64748B?style=flat-square" alt="MIT" /></a>
</p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../assets/hero-main-dark.png" />
  <source media="(prefers-color-scheme: light)" srcset="../assets/hero-main-light.png" />
  <img src="../assets/hero-main-light.png" alt="XyzCode 原生 GPU 工作台" width="100%" />
</picture>

</div>

---

## 核心亮點與一眼看懂的數據對比

| 指標 | **XyzCode v1.0（純 Rust）** | 傳統 Electron AI IDE | 純命令列 Agent |
| :--- | :--- | :--- | :--- |
| **桌面端安裝體積** | **9.58 MB**（含 CLI 壓縮包 **7.73 MB**） | 350 – 600 MB | 20 – 80 MB（無介面） |
| **外部環境依賴** | **零依賴**（原生單檔啟動） | 內嵌 Chromium + Node | 需 Node / Python |
| **閒置重繪與資料庫開銷** | **0 空轉 · 閒置幀 0 SQLite 查詢** | 背景常駐吃記憶體 | 終端輪詢 |
| **隔離並行與安全網** | **原生 Git Worktree + 卡內 Diff + 15 秒撤銷合併** | 手動切分支 / 盲目套用 | 手動 `git reset` |
| **思考強度與權限控制** | **對話列直選 6 檔思考 + 工作區 / 完全權限 / 唯讀** | 深層設定 | 僅命令列旗標 |
| **測試與編譯品質** | **94 / 94 實機測試通過 · 0 編譯警告** | 視專案而定 | 視專案而定 |

---

## 介面與核心能力導覽

### 1. 專注拍板台 (L2)：卡內實景 Diff 證據 + 15 秒撤銷安全網
背景管家在獨立 Git Worktree 完成修改與 4 階段驗證後，於拍板台頂部呈上精煉結論卡。可一鍵展開真實紅綠 Diff（快捷鍵 `D`）、鍵盤極速放行（`Y`）或退回返工（`R`），合併後提供 **15 秒安全撤銷合併條**。

<p align="center"><img src="../assets/cockpit-l2-diff-light.png" alt="專注拍板台卡內 Diff" width="100%" /></p>

### 2. 結構化輸出、分屏 Diff 與一鍵純淨匯報稿
支援即時思考抽屜、步驟清單、獨立文件卡片、按輪精確重答與編輯重送，並可將長對話過濾雜訊後一鍵匯出為專業 Markdown / 獨立 HTML 匯報稿。

<p align="center"><img src="../assets/chat-split-diff.png" alt="結構化輸出與分屏 Diff" width="100%" /></p>

### 3. 27 種職業工作台（含 AI 影片導演）與懸浮數碼蛋雷達
涵蓋軟體研發、AI 影片製作（角色錨點聖經、可靈/即夢/Runway/Sora 提示詞方言與 `.srt`/`.csv` 匯出）、法務紅藍修訂等 27 種職業；右下角懸浮數碼蛋可在背景任務驗真通過時即時彈出拍板提醒。

<table>
  <tr>
    <td width="50%"><img src="../assets/ai-video-studio.png" alt="AI 影片製作工作台" /></td>
    <td width="50%"><img src="../assets/floating-egg-radar.png" alt="懸浮數碼蛋管家雷達" /></td>
  </tr>
</table>

---

## 快速下載與編譯

- **5 平台預編譯版本**：前往 [**GitHub Releases**](https://github.com/ZackO2o/XyzCode/releases/latest) 下載 Windows x64 / macOS (Apple Silicon & Intel) / Linux (x64 & ARM64)。
- **原始碼編譯**：
  ```bash
  git clone https://github.com/ZackO2o/XyzCode.git && cd XyzCode
  RUSTFLAGS="-D warnings" cargo test --workspace
  cargo build --release --bin xyzcode-studio --bin xyzcode
  ```
- 授權條款：[MIT License](../../LICENSE) · 完整建置指南見 [BUILDING.md](../../BUILDING.md)。
