//! `xyzcode pet ...` & `xyzcode pet-float ...` CLI subcommand handlers.

use crate::cli_common::{
    check_subcmd_help, fail_err, fail_usage, is_help_flag, require_joined, require_non_empty,
};
use anyhow::Result;
use focusdeck_core::companion::FloatingPetMode;
use focusdeck_core::orchestrator::FocusOrchestrator;
use focusdeck_core::pet_dex::PetFamily;

fn parse_pet_family(raw: &str) -> Option<PetFamily> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "ember" => Some(PetFamily::Ember),
        "frost" => Some(PetFamily::Frost),
        "volt" => Some(PetFamily::Volt),
        "verdant" => Some(PetFamily::Verdant),
        "astral" => Some(PetFamily::Astral),
        "iron" => Some(PetFamily::Iron),
        "tide" => Some(PetFamily::Tide),
        "terra" => Some(PetFamily::Terra),
        "shade" => Some(PetFamily::Shade),
        "dawn" => Some(PetFamily::Dawn),
        _ => None,
    }
}

pub fn handle_pet_float_cmd(orch: &FocusOrchestrator, args: &[String]) -> Result<()> {
    const USAGE: &str = "用法: xyzcode pet-float [status | desktop | window | off]";
    if check_subcmd_help(args, USAGE) {
        return Ok(());
    }
    match args.get(1).map(String::as_str) {
        None | Some("status") => {
            println!("当前悬浮电子宠物模式：{}", orch.companion_state().floating_mode.label_zh());
        }
        Some("desktop") => {
            let _ = orch.set_floating_pet_mode(FloatingPetMode::DesktopCorner)?;
            println!("右下角悬浮电子宠物已切换为：桌面置顶悬浮");
        }
        Some("window") => {
            let _ = orch.set_floating_pet_mode(FloatingPetMode::WindowCorner)?;
            println!("右下角悬浮电子宠物已切换为：窗内右下角悬浮");
        }
        Some("off") => {
            let _ = orch.set_floating_pet_mode(FloatingPetMode::Off)?;
            println!("已关闭右下角悬浮电子宠物");
        }
        Some(other) => fail_usage(&format!("未知悬浮模式 `{}`\n{}", other, USAGE)),
    }
    Ok(())
}

pub fn handle_pet_cmd(orch: &FocusOrchestrator, args: &[String]) -> Result<()> {
    const USAGE: &str = "用法: xyzcode pet [status|adopt <family> [name]|hatch|dex [family|all]|chest|code|jogress <code>|feed-git|duck <q>|visitor|skills|card [path]|motto <text>|badges|quiz [idx]|react <text>|quests|metaverse [status|travel|build|harvest|raid|passport|visit]]";
    if check_subcmd_help(args, USAGE) {
        return Ok(());
    }
    match args.get(1).map(String::as_str) {
        None | Some("status") => print_pet_status(orch),
        Some("react") => {
            let sample = require_joined(&args[2..], "用法: xyzcode pet react <指令文本>");
            let r = orch.pet_react_to_command(&sample, false);
            println!("[{}] {} (+{} XP, +{}★)", r.stance_badge, r.speech, r.xp_bonus, r.stardust_bonus);
        }
        Some("quests") => {
            let hub = orch.pet_retention_hub();
            println!(
                "XyzCode 宠物每日连击: 🔥 {} 天 (最高 {} 天 · 🛡 {} 续火盾) | 今日任务 {}/3",
                hub.streak_days, hub.best_streak, hub.freeze_shields, hub.completed_quest_count()
            );
            for q in &hub.quests {
                println!(
                    "  {} {} ({}/{}) — +{}★ +{}XP",
                    if q.claimed { "✓" } else { "○" },
                    q.title, q.progress, q.target, q.reward_stardust, q.reward_xp
                );
            }
        }
        Some("metaverse") => handle_pet_metaverse(orch, args),
        Some("adopt") => {
            let fam_raw = args.get(2).map(String::as_str).unwrap_or("ember");
            let Some(fam) = parse_pet_family(fam_raw) else {
                fail_usage(&format!(
                    "不支持的族群 `{}`，可选: ember|frost|volt|verdant|astral|iron|tide|terra|shade|dawn",
                    fam_raw
                ));
            };
            let nick = if args.len() > 3 { args[3..].join(" ") } else { String::new() };
            let st = orch.adopt_egg_family(fam, nick)?;
            println!("领养成功！#{:03}「{}」（{}系数码蛋已放进孵化巢）", st.species_id, st.display_name(), fam.label());
        }
        Some("hatch") => match orch.hatch_companion_egg(true) {
            Ok(sp) => println!("破壳成功！已孵化为 #{:03} {}（{} · {}）", sp.id, sp.name, sp.family.label(), sp.stage.label()),
            Err(e) => fail_err(&format!("孵化失败: {}", e)),
        },
        Some("dex") => print_pet_dex(orch, args.get(2).map(String::as_str)),
        Some("chest") => match orch.open_companion_chest() {
            Ok(msg) => println!("{}", msg),
            Err(e) => fail_err(&e),
        },
        Some("code") => println!("离线联展共鸣码: {}", orch.companion_jogress_code()),
        Some("jogress") => {
            let code = require_non_empty(args.get(2), "用法: xyzcode pet jogress <XZ-XXXX-XXXX-XXXX>");
            match orch.apply_companion_jogress_code(code) {
                Ok(msg) => println!("{}", msg),
                Err(e) => fail_err(&format!("联展失败: {}", e)),
            }
        }
        Some("feed-git" | "feed") => match orch.feed_companion_from_git() {
            Ok(Some(rpt)) => println!("{}", rpt.message),
            Ok(None) => println!("最新 Commit 已投喂过，或当前目录暂无新提交"),
            Err(e) => fail_err(&format!("读取 Git 提交失败: {}", e)),
        },
        Some("duck") => {
            let q = require_joined(&args[2..], "用法: xyzcode pet duck <描述卡住的问题>");
            let r = orch.rubber_duck_with_companion(&q);
            println!("{}\n{}\n{}\n{}", r.opening, r.questions[0], r.questions[1], r.questions[2]);
        }
        Some("visitor") => match orch.check_companion_visitor() {
            Ok(msg) => println!("{}", msg),
            Err(e) => fail_err(&e),
        },
        Some("skills") => {
            let st = orch.companion_state();
            println!("=== 宠物实用工位技能 ({}/4) ===", st.unlocked_skills.len());
            for sk in focusdeck_core::pet_ecosystem::PetSkill::ALL {
                let mark = if st.unlocked_skills.contains(&sk) { "● 已学会" } else { "○ 未解锁" };
                println!("- [{}] {} ({} · {} 星尘): {}", mark, sk.label(), sk.required_stage().label(), sk.cost(), sk.desc());
            }
        }
        Some("card") => match orch.export_companion_card_svg(args.get(2).map(std::path::Path::new)) {
            Ok(path) => {
                println!("已导出宠物档案卡 (SVG): {}", path.display());
                println!("\n{}", orch.companion_profile_markdown());
            }
            Err(e) => fail_err(&format!("导出失败: {}", e)),
        },
        Some("motto" | "catchphrase") => {
            let motto = require_joined(&args[2..], "用法: xyzcode pet motto <专属口头禅>");
            match orch.set_companion_catchphrase(&motto) {
                Ok(m) => println!("{}", m),
                Err(e) => fail_err(&e),
            }
        }
        Some("badges" | "achievements") => {
            let st = orch.companion_state();
            let all = focusdeck_core::pet_ecosystem::ALL_PET_ACHIEVEMENTS;
            println!("=== 宠物工程成就勋章 ({}/{}) ===", st.achievements.len(), all.len());
            for ach in all {
                let mark = if st.achievements.iter().any(|a| a == ach.id) { "✓ 已解锁" } else { "○ 未解锁" };
                println!("- [{}] {} (+{} 星尘): {}", mark, ach.title, ach.reward_stardust, ach.condition_text);
            }
        }
        Some("quiz" | "riddle") => {
            let r = orch.current_companion_riddle();
            if let Some(choice_s) = args.get(2) {
                let Ok(c_idx) = choice_s.parse::<usize>() else {
                    fail_usage("用法: xyzcode pet quiz [0|1|2]");
                };
                let (_, msg) = orch.answer_companion_riddle(r.id, c_idx);
                println!("{}", msg);
            } else {
                println!("=== 极客暗号小谜题 #{} ===\n{}", r.id + 1, r.question);
                for (i, ch) in r.choices.iter().enumerate() {
                    println!("  [{}] {}", i, ch);
                }
                println!("回答示例: xyzcode pet quiz 0");
            }
        }
        Some(other) => fail_usage(&format!("未知 pet 子命令 `{}`\n{}", other, USAGE)),
    }
    Ok(())
}

fn print_pet_status(orch: &FocusOrchestrator) {
    let st = orch.companion_state();
    let stage = st.stage();
    let sp = st.current_species();
    let (lo, hi) = stage.threshold_range();
    println!("=== XyzCode 宠物伴侣 ===");
    println!(
        "物种: #{:03} {} ({} · {} · {} · 第{}代) | 阶段: {} ({}/{} XP) | 图鉴: {}/240",
        sp.id, sp.name, st.family.label(),
        if st.hatched { "已孵化" } else { "蛋壳孵化中" },
        st.nature.label(), st.generation, stage.label(), st.xp, hi.max(lo), st.unlocked_species.len()
    );
    println!(
        "羁绊: Lv.{} | 心情: {}% ({}) | 勋章: {}/{} | 谜题: {} 题",
        st.bond_level(), st.mood, st.mood_label(), st.achievements.len(),
        focusdeck_core::pet_ecosystem::ALL_PET_ACHIEVEMENTS.len(), st.quiz_solved
    );
    if !st.catchphrase.is_empty() {
        println!("专属口头禅: 「{}」", st.catchphrase);
    }
    println!(
        "工坊星尘: {} | 待开礼盒: {} | 奇遇: {}/12 | 探险: {}% ({}次) | 专注钟: {}轮",
        st.stardust, st.pending_chests, st.unlocked_recipes.len(),
        st.adventure_progress, st.adventures_completed, st.focus_sessions_done
    );
    println!("联展码: {}", orch.companion_jogress_code());
    if let Some(last) = st.diary.first() {
        println!("最近记录: {}", last);
    }
}

fn print_pet_dex(orch: &FocusOrchestrator, filter: Option<&str>) {
    let st = orch.companion_state();
    let all = focusdeck_core::pet_dex::all_pet_species();
    match filter {
        Some(raw) if raw.eq_ignore_ascii_case("all") => {
            println!("=== 宠物图鉴全量 ({}/{} 已解锁 · 10 族群 × 8 阶段) ===", st.unlocked_species.len(), all.len());
            for fam in PetFamily::ALL {
                let items: Vec<String> = all
                    .iter()
                    .filter(|s| s.family == fam)
                    .map(|s| format!("{}#{:03}{}", if st.unlocked_species.contains(&s.id) { "●" } else { "○" }, s.id, s.name))
                    .collect();
                println!("[{} ({}种)] {}", fam.label(), items.len(), items.join("  "));
            }
        }
        Some(raw) => {
            let Some(fam) = parse_pet_family(raw) else {
                fail_usage(&format!(
                    "未知图鉴族群 `{}`，可选: all|ember|frost|volt|verdant|astral|iron|tide|terra|shade|dawn",
                    raw
                ));
            };
            let fam_list: Vec<_> = all.iter().filter(|s| s.family == fam).collect();
            let unlocked = fam_list.iter().filter(|s| st.unlocked_species.contains(&s.id)).count();
            println!("=== {}系图鉴 ({}/{} 已解锁) ===", fam.label(), unlocked, fam_list.len());
            for s in fam_list {
                let mark = if st.unlocked_species.contains(&s.id) { "●" } else { "○" };
                println!("  {} #{:03} {:<10} [{}]", mark, s.id, s.name, s.stage.label());
            }
        }
        None => {
            println!("=== 宠物图鉴 ({}/{} 已解锁 · 10 族群 × 8 阶段 · `pet dex <family|all>` 查看全部) ===", st.unlocked_species.len(), all.len());
            for fam in PetFamily::ALL {
                let names: Vec<String> = all
                    .iter()
                    .filter(|s| s.family == fam)
                    .take(6)
                    .map(|s| format!("{}#{:03}{}", if st.unlocked_species.contains(&s.id) { "●" } else { "○" }, s.id, s.name))
                    .collect();
                println!("[{}] {} ...", fam.label(), names.join("  "));
            }
        }
    }
}

fn handle_pet_metaverse(orch: &FocusOrchestrator, args: &[String]) {
    const USAGE: &str = "用法: xyzcode pet metaverse [status | travel <biome> | build <landmark> | harvest | raid [ult] | passport | visit <code>]";
    if args.get(2).is_some_and(|s| is_help_flag(s)) {
        println!("{}", USAGE);
        return;
    }
    match args.get(2).map(String::as_str) {
        None | Some("status") => {
            let ms = orch.metaverse_state();
            println!(
                "XyzCode 数码蛋元宇宙 | 当前空岛: {} | 繁荣度: {} | 共鸣: {}/100 | 地标: {} | 广场伙伴: {} | Boss: {} ({}/{})",
                ms.current_biome.label_zh(), ms.prosperity_score(), ms.resonance_energy,
                ms.landmarks.len(), ms.peers.len(), ms.boss.name, ms.boss.current_hp, ms.boss.max_hp
            );
        }
        Some("travel") => {
            let target = require_non_empty(args.get(3), "用法: xyzcode pet metaverse travel <meadow|glacier|forge|arcade|sky>");
            match focusdeck_core::pet_metaverse::MetaverseBiome::from_str_loose(target) {
                Some(b) => match orch.metaverse_travel(b) {
                    Ok(m) => println!("{}", m),
                    Err(e) => fail_err(&e),
                },
                None => fail_usage(&format!("未知空岛 `{}`，可选: meadow|glacier|forge|arcade|sky", target)),
            }
        }
        Some("build") => {
            let target = require_non_empty(args.get(3), "用法: xyzcode pet metaverse build <campfire|coffee|telescope|fountain|arcade|sakura|crystal|portal>");
            match focusdeck_core::pet_metaverse::LandmarkKind::from_str_loose(target) {
                Some(k) => match orch.metaverse_build_landmark(k) {
                    Ok(m) => println!("{}", m),
                    Err(e) => fail_err(&e),
                },
                None => fail_usage(&format!("未知地标 `{}`，可选: campfire|coffee|telescope|fountain|arcade|sakura|crystal|portal", target)),
            }
        }
        Some("harvest") => match orch.metaverse_harvest_daily() {
            Ok(m) => println!("{}", m),
            Err(e) => fail_err(&e),
        },
        Some("raid") => {
            let use_ult = args.get(3).map(String::as_str) == Some("ult");
            println!("{}", orch.metaverse_strike_boss(use_ult).summary);
        }
        Some("passport") => println!("{}", orch.metaverse_export_passport()),
        Some("visit") => {
            let code = require_non_empty(args.get(3), "用法: xyzcode pet metaverse visit <passport_code>");
            match orch.metaverse_import_friend(code) {
                Ok(m) => println!("{}", m),
                Err(e) => fail_err(&e),
            }
        }
        Some(other) => fail_usage(&format!("未知 metaverse 子命令 `{}`\n{}", other, USAGE)),
    }
}
