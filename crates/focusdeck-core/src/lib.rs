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
    use crate::git::{
        create_hidden_checkpoint, list_git_worktrees, remove_git_worktree, restore_hidden_checkpoint,
    };
    use crate::goldmines::{
        audit_git_diff_against_contract, check_existing_test_lock, compress_tool_output_aci,
        compute_real_roi, diagnose_failure_layer, evaluate_honest_exit, generate_l5_proposal,
        is_convergence_stalled, run_harness_decay_audit, stage_permission_boundary, FailureContext,
        PipelineStage,
    };
    use crate::orchestrator::FocusOrchestrator;
    use crate::tools::{build_sanitized_shell_env, confine_path, detect_high_stakes};
    use crate::types::{
        AgentLayer, ChatMessage, ComputeProfile, ComputeSpec, ContinueMode, HonestExitKind,
        InteractionMode, LedgerEntry, TaskTrace, COORDINATOR_SESSION_ID,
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

    #[test]
    fn test_f1_atomic_turn_and_fs_fork() {
        let repo = std::env::temp_dir().join(format!("focusdeck-f1-{}", Uuid::new_v4()));
        let state = std::env::temp_dir().join(format!("focusdeck-f1-state-{}", Uuid::new_v4()));
        fs::create_dir_all(&repo).unwrap();
        let git = |args: &[&str]| {
            std::process::Command::new("git")
                .args(args)
                .current_dir(&repo)
                .output()
                .unwrap()
        };
        git(&["init", "-q"]);
        git(&["config", "user.email", "test@focusdeck.dev"]);
        git(&["config", "user.name", "FocusDeck Test"]);
        fs::write(repo.join("plan.md"), "# v1 plan\n").unwrap();
        git(&["add", "."]);
        git(&["commit", "-q", "-m", "init"]);

        let orch = FocusOrchestrator::open(Some(state.clone()), Some(repo.clone())).unwrap();
        // Record Turn #2 + checkpoint W@Turn#2
        orch.store
            .append_message(&ChatMessage {
                id: "m_t2".into(),
                session_id: COORDINATOR_SESSION_ID.into(),
                turn: 2,
                role: "user".into(),
                content: "Step 2: write v2 plan".into(),
                mode: InteractionMode::Steward,
                tool_calls: vec![],
                dispatched_task_ids: vec![],
                model_label: None,
                compacted: false,
                created_at: Utc::now().to_rfc3339(),
            })
            .unwrap();
        fs::write(repo.join("plan.md"), "# v2 plan at turn 2\n").unwrap();
        let ckpt = create_hidden_checkpoint(&repo, COORDINATOR_SESSION_ID, 2, "turn 2").unwrap();
        orch.store.add_checkpoint(&ckpt).unwrap();

        // Advance workspace further on main (Turn #3)
        fs::write(repo.join("plan.md"), "# v3 plan on main\n").unwrap();
        let fork = orch.atomic_fork_at_turn(2).expect("atomic fork at turn 2");
        assert_eq!(fork.source_turn, 2);
        assert!(fork.messages_copied >= 2);
        let wt = fork.worktree.expect("isolated worktree created at W@Turn#2");
        let forked_plan = fs::read_to_string(std::path::Path::new(&wt.worktree_path).join("plan.md")).unwrap();
        assert_eq!(forked_plan.trim(), "# v2 plan at turn 2");
        // Main workspace untouched!
        assert_eq!(fs::read_to_string(repo.join("plan.md")).unwrap().trim(), "# v3 plan on main");

        let _ = git(&["worktree", "remove", "--force", &wt.worktree_path]);
        let _ = fs::remove_dir_all(&repo);
        let _ = fs::remove_dir_all(&state);
    }

    #[test]
    fn test_f2_drift_detection_and_dual_continue_semantics() {
        let repo = std::env::temp_dir().join(format!("focusdeck-f2-{}", Uuid::new_v4()));
        let state = std::env::temp_dir().join(format!("focusdeck-f2-state-{}", Uuid::new_v4()));
        fs::create_dir_all(&repo).unwrap();
        let git = |args: &[&str]| {
            std::process::Command::new("git")
                .args(args)
                .current_dir(&repo)
                .output()
                .unwrap()
        };
        git(&["init", "-q"]);
        git(&["config", "user.email", "test@focusdeck.dev"]);
        git(&["config", "user.name", "FocusDeck Test"]);
        fs::write(repo.join("scene.json"), r#"{"objects":["cube","light"]}"#).unwrap();
        git(&["add", "."]);
        git(&["commit", "-q", "-m", "v1"]);

        let orch = FocusOrchestrator::open(Some(state.clone()), Some(repo.clone())).unwrap();
        // Trigger a high-stakes paused L2 card (captures W@v1 base_tree_sha + hidden checkpoint)
        let _task = orch
            .dispatch_task(
                "Render cleanup",
                "please run rm -rf /tmp/old_cache",
                "safe",
                vec![],
                vec![],
                false,
                None,
                None,
            )
            .unwrap();
        let l2 = orch.store.list_outbox(true);
        assert_eq!(l2.len(), 1);
        let out_id = l2[0].id.clone();

        // Before any external edit -> no drift
        let drift0 = orch.check_outbox_drift(&out_id).unwrap();
        assert!(!drift0.drifted);

        // External user edits scene.json while paused -> W@v1 -> W@v2!
        fs::write(repo.join("scene.json"), r#"{"objects":["cube"]}"#).unwrap();
        let drift1 = orch.check_outbox_drift(&out_id).unwrap();
        assert!(drift1.drifted);
        assert!(drift1.changed_files.iter().any(|f| f == "scene.json"));

        // Semantic A: resume(W@v1) forks isolated v1 branch without overwriting main W@v2!
        let msg = orch
            .continue_outbox_with_semantics(&out_id, ContinueMode::ResumeIsolatedV1, "keep v1")
            .unwrap();
        assert!(msg.contains("resume(W@v1)"));
        assert_eq!(
            fs::read_to_string(repo.join("scene.json")).unwrap(),
            r#"{"objects":["cube"]}"#,
            "Main W@v2 edit must never be overwritten!"
        );

        let _ = fs::remove_dir_all(&repo);
        let _ = fs::remove_dir_all(&state);
    }

    #[test]
    fn test_f3_f4_f5_explicit_compute_telemetry_and_flat_checkpoint_gc() {
        let repo = std::env::temp_dir().join(format!("focusdeck-f345-{}", Uuid::new_v4()));
        let state = std::env::temp_dir().join(format!("focusdeck-f345-state-{}", Uuid::new_v4()));
        fs::create_dir_all(&repo).unwrap();
        let git = |args: &[&str]| {
            std::process::Command::new("git")
                .args(args)
                .current_dir(&repo)
                .output()
                .unwrap()
        };
        git(&["init", "-q"]);
        git(&["config", "user.email", "test@focusdeck.dev"]);
        git(&["config", "user.name", "FocusDeck Test"]);
        fs::write(repo.join("a.txt"), "0").unwrap();
        git(&["add", "."]);
        git(&["commit", "-q", "-m", "init"]);

        let orch = FocusOrchestrator::open(Some(state.clone()), Some(repo.clone())).unwrap();

        // F3 + F4: L0 FS-Direct skips shell completely & logs fs_direct; L1 LocalShell logs compute_exec
        let fs_spec = ComputeSpec {
            profile: ComputeProfile::FsDirect,
            remote_target: None,
            gpu_required: false,
        };
        let (c0, out0) = orch.run_terminal_with_spec("echo hi", &fs_spec);
        assert_eq!(c0, 0);
        assert!(out0.contains("L0 FS-Direct"));

        let local_spec = ComputeSpec {
            profile: ComputeProfile::LocalShell,
            remote_target: None,
            gpu_required: false,
        };
        let _ = orch.run_terminal_with_spec("echo hello-compute", &local_spec);
        let tel = orch.get_decoupled_telemetry();
        assert_eq!(tel.fs_direct_calls, 1);
        assert_eq!(tel.compute_exec_calls, 1);
        assert_eq!(tel.fs_direct_ratio_pct, 50);

        // F5: Create 5 checkpoints, pin the oldest (#1), run Flat GC keep_latest=2 -> keeps pinned + 2 newest = 3!
        let mut ids = Vec::new();
        for i in 1..=5u32 {
            fs::write(repo.join("a.txt"), format!("v{}", i)).unwrap();
            let cp = create_hidden_checkpoint(&repo, "gc_task", i, &format!("snap {}", i)).unwrap();
            ids.push(cp.id.clone());
            orch.store.add_checkpoint(&cp).unwrap();
        }
        assert!(orch.toggle_checkpoint_pin(&ids[0]).unwrap());
        let gc = orch.run_checkpoint_flat_gc(2, false);
        assert_eq!(gc.total_before, 5);
        assert_eq!(gc.pinned_kept, 1);
        assert_eq!(gc.kept, 3);
        assert_eq!(gc.pruned_refs, 2);
        assert_eq!(orch.store.list_checkpoints(None).len(), 3);

        let _ = fs::remove_dir_all(&repo);
        let _ = fs::remove_dir_all(&state);
    }

    #[test]
    fn test_live_git_worktree_discovery_and_cleanup() {
        let repo = std::env::temp_dir().join(format!("focusdeck-wtlist-{}", Uuid::new_v4()));
        let state = std::env::temp_dir().join(format!("focusdeck-wtlist-state-{}", Uuid::new_v4()));
        fs::create_dir_all(&repo).unwrap();
        let git = |args: &[&str]| {
            std::process::Command::new("git")
                .args(args)
                .current_dir(&repo)
                .output()
                .unwrap()
        };
        git(&["init", "-q"]);
        git(&["config", "user.email", "test@focusdeck.dev"]);
        git(&["config", "user.name", "FocusDeck Test"]);
        fs::write(repo.join("README.md"), "hello\n").unwrap();
        git(&["add", "."]);
        git(&["commit", "-q", "-m", "init"]);

        let orch = FocusOrchestrator::open(Some(state.clone()), Some(repo.clone())).unwrap();
        let before = list_git_worktrees(&repo);
        assert_eq!(before.len(), 1);
        assert!(before[0].is_primary);

        let fork = orch.atomic_fork_at_turn(1).unwrap();
        let wt = fork.worktree.expect("worktree created");
        let after = list_git_worktrees(&repo);
        assert_eq!(after.len(), 2);
        assert!(after.iter().any(|w| !w.is_primary && w.branch == wt.branch));

        remove_git_worktree(&repo, &wt.worktree_path).unwrap();
        assert_eq!(list_git_worktrees(&repo).len(), 1);

        let _ = fs::remove_dir_all(&repo);
        let _ = fs::remove_dir_all(&state);
    }

    #[test]
    fn test_recent_workspaces_persistence_and_dedup() {
        let state = std::env::temp_dir().join(format!("focusdeck-recent-{}", Uuid::new_v4()));
        let ws1 = PathBuf::from("C:\\Projects\\Alpha");
        let ws2 = PathBuf::from("C:\\Projects\\Beta");
        let orch = FocusOrchestrator::open(Some(state.clone()), Some(ws1.clone())).unwrap();
        orch.set_workspace_dir(&ws2).unwrap();
        orch.set_workspace_dir(&ws1).unwrap();
        let recent = orch.recent_workspaces();
        assert_eq!(recent.len(), 2);
        assert_eq!(recent[0], "C:\\Projects\\Alpha");
        assert_eq!(recent[1], "C:\\Projects\\Beta");
        let _ = fs::remove_dir_all(&state);
    }

    #[test]
    fn test_fs_direct_at_mention_expansion_and_path_traversal_guard() {
        let repo = std::env::temp_dir().join(format!("focusdeck-at-{}", Uuid::new_v4()));
        let state = std::env::temp_dir().join(format!("focusdeck-at-state-{}", Uuid::new_v4()));
        fs::create_dir_all(repo.join("src")).unwrap();
        fs::write(repo.join("src/hello.rs"), "pub fn greet() -> &'static str { \"hi\" }\n").unwrap();

        let orch = FocusOrchestrator::open(Some(state.clone()), Some(repo.clone())).unwrap();
        // Path traversal must be blocked!
        assert!(orch.read_workspace_file_fs_direct("../secret.txt", 100).is_err());

        // Valid @mention expands via L0 FS-Direct and records fs_direct telemetry
        let (expanded, files) = orch.expand_at_mentions_fs_direct("请审查 @src/hello.rs 中的函数签名");
        assert_eq!(files, vec!["src/hello.rs"]);
        assert!(expanded.contains("pub fn greet()"));
        let tel = orch.get_decoupled_telemetry();
        assert_eq!(tel.fs_direct_calls, 1);
        assert_eq!(tel.fs_direct_ratio_pct, 100);

        // Flat file list ignores nothing in src/hello.rs
        let flat = orch.list_workspace_files_flat(20);
        assert!(flat.iter().any(|p| p == "src/hello.rs"));

        let _ = fs::remove_dir_all(&repo);
        let _ = fs::remove_dir_all(&state);
    }

    #[test]
    fn test_ssd_windows_abs_path_confinement_and_traversal_block() {
        let repo = std::env::temp_dir().join(format!("focusdeck-confine-{}", Uuid::new_v4()));
        fs::create_dir_all(repo.join("src")).unwrap();
        let file = repo.join("src/ok.rs");
        fs::write(&file, "fn main() {}\n").unwrap();

        // Both relative and standard absolute paths inside workspace must succeed
        let (_, rel1) = confine_path(&repo, "src/ok.rs").expect("relative path inside workspace");
        assert_eq!(rel1, "src/ok.rs");
        let abs_str = file.to_string_lossy().to_string();
        let (_, rel2) = confine_path(&repo, &abs_str).expect("absolute path inside workspace");
        assert_eq!(rel2, "src/ok.rs");

        // Escaping paths must be rejected
        assert!(confine_path(&repo, "../outside.rs").is_err());
        let outside = std::env::temp_dir().join("outside-file.txt");
        assert!(confine_path(&repo, &outside.to_string_lossy()).is_err());

        let _ = fs::remove_dir_all(&repo);
    }

    #[test]
    fn test_ssd_unique_checkpoint_refs_survive_flat_gc() {
        let repo = std::env::temp_dir().join(format!("focusdeck-uniqref-{}", Uuid::new_v4()));
        let state = std::env::temp_dir().join(format!("focusdeck-uniqref-state-{}", Uuid::new_v4()));
        fs::create_dir_all(&repo).unwrap();
        let git = |args: &[&str]| {
            std::process::Command::new("git")
                .args(args)
                .current_dir(&repo)
                .output()
                .unwrap()
        };
        git(&["init", "-q"]);
        git(&["config", "user.email", "test@focusdeck.dev"]);
        git(&["config", "user.name", "FocusDeck Test"]);
        fs::write(repo.join("f.txt"), "v0\n").unwrap();
        git(&["add", "."]);
        git(&["commit", "-q", "-m", "init"]);

        let orch = FocusOrchestrator::open(Some(state.clone()), Some(repo.clone())).unwrap();
        fs::write(repo.join("f.txt"), "v1\n").unwrap();
        let cp1 = create_hidden_checkpoint(&repo, "manual", 0, "snap 1").unwrap();
        orch.store.add_checkpoint(&cp1).unwrap();

        fs::write(repo.join("f.txt"), "v2\n").unwrap();
        let cp2 = create_hidden_checkpoint(&repo, "manual", 0, "snap 2").unwrap();
        orch.store.add_checkpoint(&cp2).unwrap();

        // Must have distinct ref_names even for same task_id="manual" & turn=0!
        assert_ne!(cp1.ref_name, cp2.ref_name);
        orch.toggle_checkpoint_pin(&cp2.id).unwrap();

        // Flat GC deletes cp1 ref while cp2 pinned ref stays intact & restorable!
        let gc = orch.run_checkpoint_flat_gc(0, false);
        assert_eq!(gc.pruned_refs, 1);
        assert_eq!(gc.pinned_kept, 1);

        fs::write(repo.join("f.txt"), "corrupted\n").unwrap();
        orch.rollback_checkpoint(&cp2.id).unwrap();
        assert_eq!(fs::read_to_string(repo.join("f.txt")).unwrap().trim(), "v2");

        let _ = fs::remove_dir_all(&repo);
        let _ = fs::remove_dir_all(&state);
    }

    #[test]
    fn test_ui_preferences_meta_roundtrip() {
        let state = std::env::temp_dir().join(format!("focusdeck-prefs-{}", Uuid::new_v4()));
        {
            let orch = FocusOrchestrator::open(Some(state.clone()), None).unwrap();
            orch.store.set_meta("ui_dark_mode", "0").unwrap();
            orch.store.set_meta("ui_split_ratio", "0.625").unwrap();
            orch.store.set_meta("ui_sidebar_open", "0").unwrap();
        }
        // Re-open fresh handle from SQLite WAL to verify persistence across restarts
        let orch2 = FocusOrchestrator::open(Some(state.clone()), None).unwrap();
        assert_eq!(orch2.store.get_meta("ui_dark_mode").as_deref(), Some("0"));
        assert_eq!(orch2.store.get_meta("ui_split_ratio").as_deref(), Some("0.625"));
        assert_eq!(orch2.store.get_meta("ui_sidebar_open").as_deref(), Some("0"));
        let _ = fs::remove_dir_all(&state);
    }
}
