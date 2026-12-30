<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../assets/logo-dark.png" />
  <source media="(prefers-color-scheme: light)" srcset="../assets/logo-light.png" />
  <img src="../assets/logo-light.png" alt="XyzCode Logo" width="88" />
</picture>

# XyzCode

### 단 **9.5 MB**의 100% 순수 Rust 네이티브 AI 집중 워크벤치 — Electron 없음 · Node 없음 · 버벅임 없음

**백그라운드 상주 집사 · 집중 결재 콕핏 (L2) · 6단계 사고 강도 조절 · 워크스페이스/전체 권한 즉시 선택 · 27개 직군 모드 · 데스크톱 전자알 동반자**

<p>
  <a href="../../README.md">English</a> ·
  <a href="./README.zh-CN.md">简体中文</a> ·
  <a href="./README.zh-TW.md">繁體中文</a> ·
  <a href="./README.ja.md">日本語</a> ·
  <strong>한국어</strong>
</p>

<p>
  <a href="https://github.com/ZackO2o/XyzCode/releases/latest"><img src="https://img.shields.io/badge/Release-v3.5.0-0D9488?style=flat-square" alt="v3.5.0" /></a>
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

## 한눈에 보는 성능 및 기능 비교

| 항목 | **XyzCode v3.5 (100% Pure Rust)** | 기존 Electron AI IDE | CLI 전용 에이전트 |
| :--- | :--- | :--- | :--- |
| **데스크톱 실행 파일** | **9.58 MB** (CLI 포함 ZIP **7.73 MB**) | 350 – 600 MB | 20 – 80 MB (GUI 없음) |
| **외부 런타임 의존성** | **없음** (단일 네이티브 바이너리) | Chromium + Node.js | Node / Python |
| **유휴 시 CPU / DB 부하** | **유휴 0 FPS · 프레임당 SQLite 0회** | 상시 메모리 점유 | 터미널 폴링 |
| **병렬 격리 및 안전망** | **Git Worktree 격리 + 인라인 Diff + 15초 병합 취소** | 수동 브랜치 / 맹목 적용 | 수동 `git reset` |
| **사고 강도 & 권한 제어** | **입력창에서 6단계 사고 + 워크스페이스/전체/읽기전용** | 깊은 설정 메뉴 | CLI 플래그만 지원 |
| **테스트 & 빌드 품질** | **94 / 94 테스트 통과 · 컴파일 경고 0건** | 프로젝트별 상이 | 프로젝트별 상이 |

---

## 주요 화면 미리보기

### 1. 집중 결재 콕핏 (L2) — 코드 변경 Diff를 직접 확인하고 키보드로 즉시 결재
백그라운드 집사가 격리된 Git Worktree에서 작업을 검증한 뒤 요약 카드를 올립니다. `D` 키로 실제 Diff를 펼쳐 확인하고, `Y`로 병합 승인(`15초 실행 취소` 지원), `R`로 즉시 재작업을 지시할 수 있습니다.

<p align="center"><img src="../assets/cockpit-l2-diff-light.png" alt="Focus Cockpit L2 Diff" width="100%" /></p>

### 2. 27개 직군 워크벤치 & 데스크톱 전자알 집사 레이더
소프트웨어 개발뿐 아니라 **AI 영상 제작(캐릭터 일관성 바이블, Kling/Runway/Sora 프롬프트 방언, `.srt`/`.csv` 내보내기)**, 법률 검토 등 27개 직군에 자동 최적화됩니다. 화면 우하단의 전자알 동반자가 백그라운드 승인 대기 작업을 실시간으로 알려줍니다.

<table>
  <tr>
    <td width="50%"><img src="../assets/ai-video-studio.png" alt="AI 영상 제작 워크벤치" /></td>
    <td width="50%"><img src="../assets/floating-egg-radar.png" alt="데스크톱 전자알 레이더" /></td>
  </tr>
</table>

---

## 빠른 시작

- **프리빌드 다운로드 (5개 플랫폼)**: [**GitHub Releases**](https://github.com/ZackO2o/XyzCode/releases/latest)에서 Windows x64 / macOS (Apple Silicon & Intel) / Linux (x64 & ARM64) 버전을 받으세요.
- **소스에서 빌드**:
  ```bash
  git clone https://github.com/ZackO2o/XyzCode.git && cd XyzCode
  RUSTFLAGS="-D warnings" cargo test --workspace
  cargo build --release --bin xyzcode-studio --bin xyzcode
  ```
- 라이선스: [MIT License](../../LICENSE) · 상세 빌드 안내: [BUILDING.md](../../BUILDING.md)
