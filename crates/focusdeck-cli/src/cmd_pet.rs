//! `xyzcode pet ...` & `xyzcode pet-float ...` CLI subcommand handlers.

use anyhow::Result;
use focusdeck_core::companion::FloatingPetMode;
use focusdeck_core::orchestrator::FocusOrchestrator;
use focusdeck_core::pet_dex::PetFamily;

pub fn handle_pet_float_cmd(orch: &FocusOrchestrator, args: &[String]) -> Result<()> {
    let mode_s = args.get(1).map(String::as_str).unwrap_or("status");
    match mode_s {
        "desktop" => {
            let _ = orch.set_floating_pet_mode(FloatingPetMode::DesktopCorner)?;
            println!("右下角悬浮电子宠物已切换为：桌面置顶悬浮");
        }
        "window" => {
            let _ = orch.set_floating_pet_mode(FloatingPetMode::WindowCorner)?;
            println!("右下角悬浮电子宠物已切换为：窗内右下角悬浮");
        }
        "off" => {
            let _ = orch.set_floating_pet_mode(FloatingPetMode::Off)?;
            println!("已关闭右下角悬浮电子宠物");
        }
        _ => println!("当前悬浮电子宠物模式：{}", orch.companion_state().floating_mode.label_zh()),
    }
    Ok(())
}

pub fn handle_pet_cmd(orch: &FocusOrchestrator, args: &[String]) -> Result<()> {
    let sub = args.get(1).map(String::as_str).unwrap_or("status");
    match sub {
        "react" => {
            let sample = args[2..].join(" ");
            if sample.trim().is_empty() {
                eprintln!("用法: xyzcode pet react <指令文本>");
                std::process::exit(1);
            }
            let r = orch.pet_react_to_command(&sample, false);
            println!("[{}] {} (+{} XP, +{}★)", r.stance_badge, r.speech, r.xp_bonus, r.stardust_bonus);
        }
        "quests" => {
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
        "metaverse" => handle_pet_metaverse(orch, args),
        "adopt" => {
            let fam_raw = args.get(2).map(String::as_str).unwrap_or("ember").to_ascii_lowercase();
            let fam = match fam_raw.as_str() {
                "ember" => PetFamily::Ember,
                "frost" => PetFamily::Frost,
                "volt" => PetFamily::Volt,
                "verdant" => PetFamily::Verdant,
                "astral" => PetFamily::Astral,
                "iron" => PetFamily::Iron,
                "tide" => PetFamily::Tide,
                "terra" => PetFamily::Terra,
                "shade" => PetFamily::Shade,
                "dawn" => PetFamily::Dawn,
                _ => {
                    eprintln!("不支持的族群 `{}`，可选: ember|frost|volt|verdant|astral|iron|tide|terra|shade|dawn", fam_raw);
                    std::process::exit(1);
                }
            };
            let nick = if args.len() > 3 { args[3..].join(" ") } else { String::new() };
            let st = orch.adopt_egg_family(fam, nick)?;
            println!("领养成功！#{:03}「{}」（{}系数码蛋已放进孵化巢）", st.species_id, st.display_name(), fam.label());
        }
        "hatch" => match orch.hatch_companion_egg(true) {
            Ok(sp) => println!("破壳成功！已孵化为 #{:03} {}（{} · {}）", sp.id, sp.name, sp.family.label(), sp.stage.label()),
            Err(e) => {
                eprintln!("孵化失败: {}", e);
                std::process::exit(1);
            }
        },
        "dex" => {
            let st = orch.companion_state();
            let all = focusdeck_core::pet_dex::all_pet_species();
            println!("=== 宠物图鉴 ({}/{} 已解锁 · 10 族群 × 8 阶段) ===", st.unlocked_species.len(), all.len());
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
        "chest" => match orch.open_companion_chest() {
            Ok(msg) => println!("{}", msg),
            Err(e) => { eprintln!("{}", e); std::process::exit(1); }
        },
        "code" => println!("离线联展共鸣码: {}", orch.companion_jogress_code()),
        "jogress" => {
            let Some(code) = args.get(2) else {
                eprintln!("用法: xyzcode pet jogress <XZ-XXXX-XXXX-XXXX>");
                std::process::exit(1);
            };
            match orch.apply_companion_jogress_code(code) {
                Ok(msg) => println!("{}", msg),
                Err(e) => { eprintln!("联展失败: {}", e); std::process::exit(1); }
            }
        }
        "feed-git" | "feed" => match orch.feed_companion_from_git() {
            Ok(Some(rpt)) => println!("{}", rpt.message),
            Ok(None) => println!("最新 Commit 已投喂过，或当前目录暂无新提交"),
            Err(e) => eprintln!("读取 Git 提交失败: {}", e),
        },
        "duck" => {
            let q = args[2..].join(" ");
            if q.trim().is_empty() {
                eprintln!("用法: xyzcode pet duck <描述卡住的问题>");
                std::process::exit(1);
            }
            let r = orch.rubber_duck_with_companion(&q);
            println!("{}\n{}\n{}\n{}", r.opening, r.questions[0], r.questions[1], r.questions[2]);
        }
        "visitor" => match orch.check_companion_visitor() {
            Ok(msg) => println!("{}", msg),
            Err(e) => println!("{}", e),
        },
        "skills" => {
            let st = orch.companion_state();
            println!("=== 宠物实用工位技能 ({}/4) ===", st.unlocked_skills.len());
            for sk in focusdeck_core::pet_ecosystem::PetSkill::ALL {
                let mark = if st.unlocked_skills.contains(&sk) { "● 已学会" } else { "○ 未解锁" };
                println!("- [{}] {} ({} · {} 星尘): {}", mark, sk.label(), sk.required_stage().label(), sk.cost(), sk.desc());
            }
        }
        "card" => match orch.export_companion_card_svg(args.get(2).map(std::path::Path::new)) {
            Ok(path) => {
                println!("已导出宠物档案卡 (SVG): {}", path.display());
                println!("\n{}", orch.companion_profile_markdown());
            }
            Err(e) => { eprintln!("导出失败: {}", e); std::process::exit(1); }
        },
        "motto" | "catchphrase" => match orch.set_companion_catchphrase(&args[2..].join(" ")) {
            Ok(m) => println!("{}", m),
            Err(e) => { eprintln!("{}", e); std::process::exit(1); }
        },
        "badges" | "achievements" => {
            let st = orch.companion_state();
            let all = focusdeck_core::pet_ecosystem::ALL_PET_ACHIEVEMENTS;
            println!("=== 宠物工程成就勋章 ({}/{}) ===", st.achievements.len(), all.len());
            for ach in all {
                let mark = if st.achievements.iter().any(|a| a == ach.id) { "✓ 已解锁" } else { "○ 未解锁" };
                println!("- [{}] {} (+{} 星尘): {}", mark, ach.title, ach.reward_stardust, ach.condition_text);
            }
        }
        "quiz" | "riddle" => {
            let r = orch.current_companion_riddle();
            if let Some(choice_s) = args.get(2) {
                if let Ok(c_idx) = choice_s.parse::<usize>() {
                    let (_, msg) = orch.answer_companion_riddle(r.id, c_idx);
                    println!("{}", msg);
                } else {
                    println!("用法: xyzcode pet quiz [0|1|2]");
                }
            } else {
                println!("=== 极客暗号小谜题 #{} ===\n{}", r.id + 1, r.question);
                for (i, ch) in r.choices.iter().enumerate() {
                    println!("  [{}] {}", i, ch);
                }
                println!("回答示例: xyzcode pet quiz 0");
            }
        }
        _ => {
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
    }
    Ok(())
}

fn handle_pet_metaverse(orch: &FocusOrchestrator, args: &[String]) {
    let action = args.get(2).map(String::as_str).unwrap_or("status");
    match action {
        "travel" => {
            let target = args.get(3).map(String::as_str).unwrap_or("meadow_hub");
            match focusdeck_core::pet_metaverse::MetaverseBiome::from_str_loose(target) {
                Some(b) => match orch.metaverse_travel(b) { Ok(m) => println!("{}", m), Err(e) => eprintln!("{}", e) },
                None => eprintln!("未知空岛 `{}`，可选: meadow|glacier|forge|arcade|sky", target),
            }
        }
        "build" => {
            let target = args.get(3).map(String::as_str).unwrap_or("campfire");
            match focusdeck_core::pet_metaverse::LandmarkKind::from_str_loose(target) {
                Some(k) => match orch.metaverse_build_landmark(k) { Ok(m) => println!("{}", m), Err(e) => eprintln!("{}", e) },
                None => eprintln!("未知地标 `{}`，可选: campfire|coffee|telescope|fountain|arcade|sakura|crystal|portal", target),
            }
        }
        "harvest" => match orch.metaverse_harvest_daily() { Ok(m) => println!("{}", m), Err(e) => eprintln!("{}", e) },
        "raid" => {
            let use_ult = args.get(3).map(String::as_str) == Some("ult");
            println!("{}", orch.metaverse_strike_boss(use_ult).summary);
        }
        "passport" => println!("{}", orch.metaverse_export_passport()),
        "visit" => {
            let code = args.get(3).map(String::as_str).unwrap_or("");
            match orch.metaverse_import_friend(code) { Ok(m) => println!("{}", m), Err(e) => eprintln!("{}", e) }
        }
        _ => {
            let ms = orch.metaverse_state();
            println!(
                "XyzCode 数码蛋元宇宙 | 当前空岛: {} | 繁荣度: {} | 共鸣: {}/100 | 地标: {} | 广场伙伴: {} | Boss: {} ({}/{})",
                ms.current_biome.label_zh(), ms.prosperity_score(), ms.resonance_energy,
                ms.landmarks.len(), ms.peers.len(), ms.boss.name, ms.boss.current_hp, ms.boss.max_hp
            );
        }
    }
}
