//! FocusDeck Studio Core — 100% Pure Rust Multi-Agent Focus Workbench Engine.

pub mod agent;
pub mod git;
pub mod goldmines;
pub mod notify;
pub mod orchestrator;
pub mod professions;
pub mod store;
pub mod tools;
pub mod types;

#[cfg(test)]
mod tests {
    use crate::git::{create_hidden_checkpoint, restore_hidden_checkpoint};
    use crate::goldmines::{
        audit_git_diff_against_contract, check_existing_test_lock, compress_tool_output_aci,
        compute_real_roi, diagnose_failure_layer, evaluate_honest_exit, generate_l5_proposal,
        is_convergence_stalled, run_harness_decay_audit, stage_permission_boundary, FailureContext,
        PipelineStage,
    };
    use crate::orchestrator::FocusOrchestrator;
    use crate::tools::{build_sanitized_shell_env, detect_high_stakes};
    use crate::types::{
        AgentLayer, ChatMessage, HonestExitKind, InteractionMode, LedgerEntry, TaskTrace,
        COORDINATOR_SESSION_ID,
    };
    use chrono::{Duration, Utc};
    use std::fs;
    use std::path::PathBuf;
    use std::process::Command;
    use uuid::Uuid;

    fn make_temp_dir(prefix: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("{}_{}", prefix, &Uuid::new_v4().to_string()[..8]));
        fs::create_dir_all(&p).unwrap();
        p
    }

    #[test]
    fn test_goldmine1_existing_test_lock_and_contract_diff_audit() {
        let repo = make_temp_dir("fd_rs_gm1");
        Command::new("git").args(["init", "-b", "main"]).current_dir(&repo).output().unwrap();
        Command::new("git").args(["config", "user.email", "t@focusdeck.rs"]).current_dir(&repo).output().unwrap();
        Command::new("git").args(["config", "user.name", "FocusDeck"]).current_dir(&repo).output().unwrap();
        fs::create_dir_all(repo.join("tests")).unwrap();
        fs::create_dir_all(repo.join("src")).unwrap();
        fs::write(repo.join("tests/auth.spec.ts"), "expect(1).toBe(1)\n").unwrap();
        fs::write(repo.join("src/app.ts"), "export const x = 1\n").unwrap();
        Command::new("git").args(["add", "-A"]).current_dir(&repo).output().unwrap();
        Command::new("git").args(["commit", "-m", "init"]).current_dir(&repo).output().unwrap();

        // Pre-tool lock blocks editing existing test in HEAD, allows brand new test!
        assert!(check_existing_test_lock(&repo, "tests/auth.spec.ts", true).is_err());
        assert!(check_existing_test_lock(&repo, "tests/new_case.spec.ts", true).is_ok());

        // Even if Bash tampers with existing test, post-run Git Diff Truth Check catches it!
        fs::write(repo.join("tests/auth.spec.ts"), "// hacked\n").unwrap();
        let audit = audit_git_diff_against_contract(&repo, &["src/app.ts".into()], true, true);
        assert!(!audit.passed);
        assert_eq!(audit.tampered_existing_tests, vec!["tests/auth.spec.ts".to_string()]);

        let _ = fs::remove_dir_all(&repo);
    }

    #[test]
    fn test_goldmine2_three_honest_exits_and_stall_convergence() {
        assert!(!is_convergence_stalled(&[12, 7, 4]));
        assert!(is_convergence_stalled(&[12, 7, 4, 4, 4]));
        assert!(is_convergence_stalled(&[9, 3, 5, 5]));

        assert_eq!(evaluate_honest_exit(0, &[3, 0], 1, 3, 10_000, 300_000), Some(HonestExitKind::Success));
        assert_eq!(evaluate_honest_exit(4, &[7, 4, 4, 4], 1, 5, 10_000, 300_000), Some(HonestExitKind::Stall));
        assert_eq!(evaluate_honest_exit(2, &[5, 2], 1, 5, 310_000, 300_000), Some(HonestExitKind::Budget));
    }

    #[test]
    fn test_goldmine3_aci_dual_track_log_compression() {
        let mut huge = String::new();
        for i in 0..400 {
            if i == 250 {
                huge.push_str("error[E0308]: mismatched types in src/main.rs:42\n");
            } else {
                huge.push_str(&format!("compiling verbose noise line {} ...\n", i));
            }
        }
        let aci = compress_tool_output_aci("cargo test", 101, &huge);
        assert!(aci.was_compressed);
        assert!(aci.compressed_chars < aci.raw_chars / 4);
        assert!(aci.for_model.contains("error[E0308]"));
    }

    #[test]
    fn test_goldmine4_layer_doctor_and_goldmine5_decay_and_l5() {
        let diag = diagnose_failure_layer(&FailureContext {
            tampered_tests: &["tests/core.spec.ts".into()],
            out_of_contract_files: &[],
            defect_history: &[2, 2, 2],
            max_tool_raw_chars: 1000,
            budget_fuse_tripped: false,
            high_stakes_blocked: false,
            error_message: "",
            overlapping_workspace: false,
        });
        assert_eq!(diag.code, 10);
        assert_eq!(diag.layer, AgentLayer::Loop);

        // Harness Decay audit flags old zero-hit rules
        let old_rule = LedgerEntry {
            id: "led_old".into(),
            kind: "constraint".into(),
            content: "旧模型临时规矩".into(),
            status: "active".into(),
            hit_count: 0,
            last_hit_at: None,
            created_model: Some("OldModel-v1".into()),
            created_at: (Utc::now() - Duration::days(20)).to_rfc3339(),
        };
        let decay = run_harness_decay_audit(&[old_rule], &[], "DeepSeek/deepseek-chat");
        assert_eq!(decay.len(), 1);

        // L5 proposal clusters repeated failures
        let traces = vec![
            TaskTrace {
                id: "t1".into(),
                task_id: "k1".into(),
                step: "verify".into(),
                attempt: 1,
                passed: false,
                fail_code: Some(10),
                layer: Some(AgentLayer::Loop),
                detail: "tampered test".into(),
                weighted_tau: 1200,
                duration_ms: 400,
                created_at: Utc::now().to_rfc3339(),
            },
            TaskTrace {
                id: "t2".into(),
                task_id: "k2".into(),
                step: "verify".into(),
                attempt: 1,
                passed: false,
                fail_code: Some(10),
                layer: Some(AgentLayer::Loop),
                detail: "tampered test again".into(),
                weighted_tau: 1500,
                duration_ms: 500,
                created_at: Utc::now().to_rfc3339(),
            },
        ];
        let prop = generate_l5_proposal(&traces).unwrap();
        assert_eq!(prop.top_failure_code, 10);
        assert_eq!(prop.occurrence_count, 2);
    }

    #[test]
    fn test_goldmine6_lethal_trifecta_stage_boundaries_and_secret_proxy() {
        let triage = stage_permission_boundary(PipelineStage::Triage);
        assert!(triage.sees_raw_untrusted_input && triage.read_only && !triage.allow_shell && !triage.allow_external_comms);

        let fix = stage_permission_boundary(PipelineStage::Fix);
        assert!(!fix.sees_raw_untrusted_input && !fix.allow_external_comms);

        assert!(detect_high_stakes("git push --force origin main").is_some());
        let env = build_sanitized_shell_env();
        assert_eq!(env.get("FOCUSDECK_SANDBOX").map(String::as_str), Some("1"));
    }

    #[test]
    fn test_hidden_git_checkpoint_lossless_restore_and_fts5_recall() {
        let repo = make_temp_dir("fd_rs_git");
        Command::new("git").args(["init", "-b", "main"]).current_dir(&repo).output().unwrap();
        Command::new("git").args(["config", "user.email", "t@focusdeck.rs"]).current_dir(&repo).output().unwrap();
        Command::new("git").args(["config", "user.name", "FocusDeck"]).current_dir(&repo).output().unwrap();
        fs::write(repo.join("lib.rs"), "pub fn v() -> i32 { 1 }\n").unwrap();
        Command::new("git").args(["add", "-A"]).current_dir(&repo).output().unwrap();
        Command::new("git").args(["commit", "-m", "init"]).current_dir(&repo).output().unwrap();

        fs::write(repo.join("lib.rs"), "pub fn v() -> i32 { 2 }\n").unwrap();
        let ckpt = create_hidden_checkpoint(&repo, "task_x", 1, "bump v2").unwrap();
        assert!(ckpt.ref_name.starts_with("refs/focusdeck/checkpoints/"));

        // Verify git log still has ONLY 1 commit!
        let count_out = Command::new("git").args(["rev-list", "--count", "HEAD"]).current_dir(&repo).output().unwrap();
        assert_eq!(String::from_utf8_lossy(&count_out.stdout).trim(), "1");

        // Break file then restore hidden checkpoint
        fs::write(repo.join("lib.rs"), "BROKEN\n").unwrap();
        restore_hidden_checkpoint(&ckpt).unwrap();
        assert_eq!(fs::read_to_string(repo.join("lib.rs")).unwrap().trim(), "pub fn v() -> i32 { 2 }");

        // SQLite FTS5 retains compacted turns verbatim
        let state = make_temp_dir("fd_rs_state");
        let orch = FocusOrchestrator::open(Some(state.clone()), Some(repo.clone())).unwrap();
        for i in 2..=16 {
            orch.store
                .append_message(&ChatMessage {
                    id: format!("m_{}", i),
                    session_id: COORDINATOR_SESSION_ID.into(),
                    turn: i,
                    role: "user".into(),
                    content: if i == 4 {
                        "关键决策：全面采用 Pure Rust 重构 FocusDeck 引擎".into()
                    } else {
                        format!("普通记录第 {} 轮", i)
                    },
                    mode: InteractionMode::Steward,
                    tool_calls: vec![],
                    dispatched_task_ids: vec![],
                    model_label: None,
                    compacted: false,
                    created_at: Utc::now().to_rfc3339(),
                })
                .unwrap();
        }
        assert!(orch.store.soft_compact(COORDINATOR_SESSION_ID, 6) > 5);
        let hits = orch.store.search_recall("Pure Rust", Some(COORDINATOR_SESSION_ID), 2);
        assert!(!hits.is_empty());
        assert!(hits.iter().any(|h| h.turn == 4));

        // Real ROI calculation sanity
        let roi = compute_real_roi(&orch.store.list_tasks(), 0, 12_000);
        assert_eq!(roi.aci_chars_saved, 12_000);

        let _ = fs::remove_dir_all(&repo);
        let _ = fs::remove_dir_all(&state);
    }
}
