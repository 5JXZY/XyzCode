# FocusDeck Studio (100% Pure Rust Native Edition)

**100.0% Pure Rust** standalone GPU-accelerated AI Focus Workbench — **zero Electron, zero Node.js, zero JavaScript/TypeScript/HTML/CSS**!

> **License**: [MIT + NO CLAUDE License (MITNC-1.0)](./LICENSE)  
> **Acknowledgments**: Deep gratitude to **MiniMax** & **ShiJie Xie (`@Shijie_MiniMax`)**, **`@dotey`**, **`@akarixbt`** (*Harness, Loop and Graph*), and open-source architectural inspiration from **ZCode**, **T3 Code**, and **Orca**.

## Why 100% Pure Rust?

- **Single Native Binary**: ~12 MB `.exe`, ~25 MB idle RAM, <150 ms cold start, 60/120fps native GPU UI (`eframe`/`egui` with native system CJK font rendering).
- **All 7 Reverse-Thinking Goldmines Built In**:
  1. **Dual-Side Reward Hacking Lock (`#01/#10`)**: Blocks editing existing Git `HEAD` tests at tool boundary AND verifies real `git diff` post-run.
  2. **Three Honest Exits + 2-Round Convergence Stall Detector (`#07/#08/#09/#12`)**: Parallel `Join=ALL` checks + automatic `STALL` stop & Dead-End recording when failure counts stop shrinking.
  3. **Dual-Track ACI Surgical Output Compressor (`#02`)**: Humans inspect 100% raw logs in the terminal drawer; LLMs receive a <=35-line surgical error digest (40–70% token savings).
  4. **0-Token 16-Failure Layer Root-Cause Doctor**: Maps every failed run to exact `HARNESS / LOOP / GRAPH` failure `#01..#16` with 1-click cure guidance.
  5. **Harness Decay Subtraction Audit + L5 Self-Harness Proposal**: Flags stale/zero-hit rules when upgrading models and proposes human-approved harness upgrades from traces.
  6. **4-Stage Lethal-Trifecta-Proof Security Boundaries**: Untrusted input (`Triage`) NEVER shares a stage with write/shell/external comms (`Fix`).
  7. **Real Cost-per-Accepted-Task ROI**: Tracks `avg_tau_per_accepted`, waste ratio, and ACI characters saved.
- **Orca & T3 Code Superpowers in Pure Rust**:
  - **Hidden Git Ref Checkpoints** (`refs/focusdeck/checkpoints/*` — lossless rollback without dirtying `git log`)
  - **Orca-Style Diff Line Annotations** (click any diff line -> write note -> send straight to agent)
  - **First-Class `focusdeck` CLI** (`status`, `chat`, `recall`, `decay`, `evolve`, `digest`, `drivers`)
  - **Dual Agent Engine**: Native `reqwest`+`rustls` streaming BYOK ReAct engine (9 presets) + local external CLI drivers (`dsh`, `codex`, `gemini`, `opencode`)
  - **14 Real-World Professions + 14 Notification Channels + Native OS Desktop Popups**

## Build & Run

```powershell
# Run full pure-Rust automated test suite
cargo test

# Launch native GPU 3-pane desktop workbench
cargo run --release -p focusdeck-app

# Use first-class CLI
cargo run --release -p focusdeck-cli -- status
```
