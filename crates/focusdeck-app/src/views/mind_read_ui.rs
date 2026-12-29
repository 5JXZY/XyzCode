//! XyzCode v3.0 Mind-Read UI Components (100% Pure Rust, Glacier Porcelain & Seafoam Mint):
//! 1. New-Session "你想做什么？" Intent Launchpad (8 super-domains · 24 curated professions · Meta-Profession Synthesizer)
//! 2. Live 0-Token Mind-Read Bar (Intent Switch Suggestion · 3-Sec Clarity Capsules · Oracle 3.0 "猜你下一招" Radar)
//! 3. Adaptive Right-Pane Canvases: Redline 红蓝修订对照 · Storyboard 分镜 & Moodboard 视觉参考墙 · Decision Matrix 决策矩阵

use crate::modals::modal_sheet_frame;
use crate::state::FocusDeckApp;
use crate::theme::Palette;
use crate::widgets::{
    btn_accent, btn_ghost, btn_primary, btn_secondary, hairline_divider, pill_badge,
    studio_text_input, truncate_chars, Tone,
};
use eframe::egui::{self, Align, Color32, CornerRadius, Frame, Margin, RichText, Stroke, Vec2};
use focusdeck_core::mind_read::{compute_redline_lines, extract_markdown_table, RedlineKind};
use focusdeck_core::oracle::MoveCondition;
use focusdeck_core::professions::{all_professions, ProfessionDomain, WorkspaceCanvasKind};
use focusdeck_core::tools::{
    desktop::{paste_clipboard_image_attachment, reveal_in_file_manager},
    load_image_attachment,
};
use focusdeck_core::types::COORDINATOR_SESSION_ID;

impl FocusDeckApp {
    /// 1. New-Session "你想做什么？" Mind-Read Launchpad Spotlight Sheet (Esc to close, never crushes chat!)
    pub(crate) fn render_intent_launchpad_modal(&mut self, ctx: &egui::Context, p: &Palette) {
        if !self.show_intent_launchpad {
            return;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.show_intent_launchpad = false;
            return;
        }
        let active_prof = self.orch.resolved_profession();
        let customs = self.orch.list_custom_professions();
        let mind_graph = self.orch.personal_mind_graph();

        egui::Window::new("xyzcode_intent_launchpad")
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .fixed_size(Vec2::new(660.0, 390.0))
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .frame(modal_sheet_frame(p))
            .show(ctx, |ui| {
                ui.vertical(|ui| {
                    ui.set_width(ui.available_width());
                    // Header
                    ui.horizontal(|ui| {
                        pill_badge(ui, p, "读心启动台 v3.0", Tone::Brand);
                        ui.label(
                            RichText::new("你想做什么？选方向或直接打字/拖文件，工作台自动变形")
                                .color(p.fg)
                                .strong()
                                .size(13.2),
                        );
                        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                            if btn_ghost(ui, p, "×").on_hover_text("收起 (Esc)").clicked() {
                                self.show_intent_launchpad = false;
                            }
                        });
                    });
                    ui.add_space(10.0);

                    // 8 Super-Category Domain Pills
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                        for dom in ProfessionDomain::ALL {
                            let selected = self.launchpad_domain == dom;
                            let resp = if selected {
                                btn_accent(ui, p, dom.label())
                            } else {
                                btn_secondary(ui, p, dom.label())
                            };
                            if resp.on_hover_text(dom.tagline()).clicked() {
                                self.launchpad_domain = dom;
                            }
                        }
                    });
                    ui.add_space(10.0);
                    hairline_divider(ui, p);
                    ui.add_space(10.0);

                    // Sub-archetypes or Meta-Profession Synthesizer
                    if self.launchpad_domain == ProfessionDomain::Custom {
                        ui.label(
                            RichText::new("元职业工坊 · 一句话克隆全世界任意职业工作台（自动装配 5 格角色条、画布、红线与连招）")
                                .color(p.fg_muted)
                                .size(11.6),
                        );
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            let te = studio_text_input(
                                ui,
                                p,
                                &mut self.custom_prof_input,
                                "例：半导体封装工艺工程师 / 宠物医院院长 / 婚礼总策划 / 高中物理名师...",
                                false,
                                (ui.available_width() - 122.0).max(160.0),
                            );
                            let create_now = (te.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)))
                                || btn_primary(ui, p, "✨ 生成工作台").clicked();
                            if create_now && !self.custom_prof_input.trim().is_empty() {
                                let desc = std::mem::take(&mut self.custom_prof_input);
                                match self.orch.create_custom_profession(&desc) {
                                    Ok(pack) => {
                                        self.right_canvas_mode = pack.canvas_kind;
                                        self.show_intent_launchpad = false;
                                        self.set_toast(format!(
                                            "已生成专属工作台「{}」· 右屏切换为「{}」",
                                            pack.name,
                                            pack.canvas_kind.label()
                                        ));
                                    }
                                    Err(e) => self.set_toast(format!("生成失败: {}", e)),
                                }
                            }
                        });
                        if !customs.is_empty() {
                            ui.add_space(8.0);
                            ui.horizontal_wrapped(|ui| {
                                ui.label(RichText::new("已创建专属工作台:").color(p.fg_subtle).size(11.0));
                                for cp in &customs {
                                    let is_cur = active_prof.id == cp.id;
                                    let btn = if is_cur {
                                        btn_primary(ui, p, &cp.name)
                                    } else {
                                        btn_secondary(ui, p, &cp.name)
                                    };
                                    if btn.clicked() {
                                        if let Ok(rp) = self.orch.switch_profession_with_mind_graph(&cp.id) {
                                            self.right_canvas_mode = rp.canvas_kind;
                                            self.show_intent_launchpad = false;
                                            self.set_toast(format!("已切换至自定义工作台「{}」", rp.name));
                                        }
                                    }
                                    if btn_ghost(ui, p, "×").on_hover_text("删除此自定义工作台").clicked() {
                                        let _ = self.orch.delete_custom_profession(&cp.id);
                                    }
                                }
                            });
                        }
                    } else {
                        let domain_profs: Vec<_> = all_professions()
                            .iter()
                            .filter(|pr| pr.domain == self.launchpad_domain)
                            .collect();
                        ui.label(
                            RichText::new(format!("{} · 选择细分专家角色（点击即刻变形工作台）", self.launchpad_domain.label()))
                                .color(p.fg_muted)
                                .size(11.4),
                        );
                        ui.add_space(6.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                            for pr in domain_profs {
                                let is_cur = active_prof.id == pr.id;
                                let lbl = format!("{} · {}", pr.name, pr.canvas_kind.label());
                                let r = if is_cur {
                                    btn_primary(ui, p, &lbl)
                                } else {
                                    btn_secondary(ui, p, &lbl)
                                };
                                if r.on_hover_text(pr.tagline).clicked() {
                                    if let Ok(rp) = self.orch.switch_profession_with_mind_graph(pr.id) {
                                        self.right_canvas_mode = rp.canvas_kind;
                                        if matches!(
                                            rp.domain,
                                            ProfessionDomain::LegalCompliance | ProfessionDomain::FinanceAnalysis
                                        ) {
                                            self.orch.set_pii_shield_enabled(true);
                                        }
                                        self.show_intent_launchpad = false;
                                        self.set_toast(format!(
                                            "工作台已变形为「{}」· 右屏：{}",
                                            rp.name,
                                            rp.canvas_kind.label()
                                        ));
                                    }
                                }
                            }
                        });
                    }

                    ui.add_space(12.0);
                    hairline_divider(ui, p);
                    ui.add_space(8.0);
                    // Bottom strip: Companion persona + Frequent Mind-Graph + Red-Blue Roundtable
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
                        ui.label(
                            RichText::new(format!("伴侣人设：{} ({})", active_prof.companion_persona.0, active_prof.companion_persona.1))
                                .color(p.fg_subtle)
                                .size(11.0),
                        );
                        let top_mg = mind_graph.top_professions(2);
                        if !top_mg.is_empty() {
                            ui.label(RichText::new("· 常用:").color(p.fg_subtle).size(10.8));
                            for (pid, cnt) in top_mg {
                                let rp = focusdeck_core::professions::resolve_profession(&pid, &customs);
                                if btn_ghost(ui, p, &format!("{} ({})", truncate_chars(&rp.name, 8), cnt)).clicked() {
                                    if let Ok(switched) = self.orch.switch_profession_with_mind_graph(&pid) {
                                        self.right_canvas_mode = switched.canvas_kind;
                                        self.show_intent_launchpad = false;
                                        self.set_toast(format!("已切换至「{}」", switched.name));
                                    }
                                }
                            }
                        }
                        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                            let (ra, _, rb, _) = &active_prof.adversarial_pair;
                            let rt_lbl = format!("⚔ 红蓝圆桌 ({} vs {})", truncate_chars(ra, 6), truncate_chars(rb, 6));
                            if btn_accent(ui, p, &rt_lbl)
                                .on_hover_text("一键启动双视角对抗审阅，把方案漏洞与风险盲区全部炸出来")
                                .clicked()
                            {
                                let topic = if self.chat_input.trim().is_empty() {
                                    format!("围绕当前工作区与「{}」核心目标展开红蓝对抗评审", active_prof.name)
                                } else {
                                    std::mem::take(&mut self.chat_input)
                                };
                                match self.orch.launch_adversarial_roundtable(&topic) {
                                    Ok(_) => {
                                        self.show_intent_launchpad = false;
                                        self.set_toast(format!("已启动红蓝对抗专家圆桌：{} vs {}", ra, rb));
                                    }
                                    Err(e) => self.set_toast(format!("启动失败: {}", e)),
                                }
                                ctx.request_repaint();
                            }
                        });
                    });
                });
            });
    }

    /// 2. Live 0-Token Mind-Read Strip + 3-Second Clarity Capsules + Oracle 3.0 "猜你下一招" Radar
    pub(super) fn render_live_mind_read_bar(&mut self, ui: &mut egui::Ui, p: &Palette, is_busy: bool) {
        let suggestion = self
            .orch
            .infer_live_intent(&self.chat_input, &self.dropped_doc_names);

        // (A) Live Profession Auto-Switch Banner (0-Token <1ms detection!)
        if suggestion.should_suggest_switch && !self.chat_input.trim().is_empty() {
            Frame::NONE
                .fill(p.accent_surface)
                .corner_radius(CornerRadius::same(8))
                .stroke(Stroke::new(1.0_f32, p.accent_border))
                .inner_margin(Margin::symmetric(9, 4))
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(6.0, 3.0);
                        pill_badge(
                            ui,
                            p,
                            &format!("读心 {}%", suggestion.confidence_pct),
                            Tone::Brand,
                        );
                        ui.label(
                            RichText::new(&suggestion.reason)
                                .color(p.accent_fg)
                                .strong()
                                .size(11.0),
                        );
                        if btn_accent(ui, p, &format!("切到「{}」", suggestion.detected_prof_name)).clicked() {
                            if let Ok(rp) = self
                                .orch
                                .switch_profession_with_mind_graph(&suggestion.detected_prof_id)
                            {
                                self.right_canvas_mode = rp.canvas_kind;
                                if suggestion.suggest_pii_shield {
                                    self.orch.set_pii_shield_enabled(true);
                                }
                                self.set_toast(format!(
                                    "已智能变形为「{}」工作台 · 右屏：{}",
                                    rp.name,
                                    rp.canvas_kind.label()
                                ));
                            }
                        }
                        if suggestion.suggest_pii_shield && !self.orch.pii_shield_enabled() {
                            if btn_secondary(ui, p, "开启脱敏盾").clicked() {
                                self.orch.set_pii_shield_enabled(true);
                                self.set_toast("已开启本地 0-Token 隐私脱敏盾（敏感信息绝不上云）");
                            }
                        }
                    });
                });
            ui.add_space(4.0);
        }

        // (B) 3-Second Quick-Answer Clarity Capsules (only when user started typing a short/vague prompt!)
        if !is_busy
            && !self.chat_input.trim().is_empty()
            && suggestion.clarity_pct > 0
            && suggestion.clarity_pct < 75
            && !suggestion.clarify_chips.is_empty()
        {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(4.0, 3.0);
                ui.label(
                    RichText::new(format!("补全意图 ({}%):", suggestion.clarity_pct))
                        .color(p.fg_subtle)
                        .size(10.4),
                );
                for (group_name, opts) in suggestion.clarify_chips.iter().take(2) {
                    for opt in opts.iter().take(3) {
                        let tag = format!("{}·{}", group_name, opt);
                        if !self.chat_input.contains(opt)
                            && btn_ghost(ui, p, &tag).clicked()
                        {
                            self.chat_input.push_str(&format!(" [{}：{}]", group_name, opt));
                        }
                    }
                }
            });
            ui.add_space(3.0);
        }

        // (C) Oracle 3.0 "猜你下一招" Single-Row Compact Pre-Queue Strip (fits cleanly on 1 sleek row!)
        let prof = self.orch.resolved_profession();
        if !prof.next_moves.is_empty() && (is_busy || self.chat_input.trim().is_empty()) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                ui.label(RichText::new("下一招:").color(p.fg_subtle).size(10.2));
                for (idx, (lbl, prompt_txt)) in prof.next_moves.iter().take(3).enumerate() {
                    let chip_lbl = truncate_chars(lbl, 10);
                    if ui
                        .add(
                            egui::Button::new(RichText::new(chip_lbl).color(p.fg_muted).size(10.2))
                                .fill(p.card_elevated)
                                .stroke(Stroke::new(1.0_f32, p.border))
                                .corner_radius(CornerRadius::same(6))
                                .min_size(Vec2::new(0.0, 20.0)),
                        )
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .on_hover_text(format!("Alt+{} · {}", idx + 1, prompt_txt))
                        .clicked()
                    {
                        self.orch.record_mind_graph_next_move(lbl);
                        if is_busy {
                            match self.orch.enqueue_speculative_move(
                                "coordinator",
                                MoveCondition::OnSuccess,
                                prompt_txt,
                            ) {
                                Ok(mv) => self.set_toast(format!(
                                    "已预排 Step +{}「{}」，本轮绿灯后 0 秒自动衔接！",
                                    mv.step_order, lbl
                                )),
                                Err(e) => self.set_toast(e.to_string()),
                            }
                        } else {
                            self.chat_input = prompt_txt.clone();
                            self.set_toast(format!("已填入预判招式「{}」，按 Enter 立即执行", lbl));
                        }
                    }
                }
            });
            ui.add_space(4.0);
        }
    }

    /// Standalone Privacy Shield Config Popover (always opens cleanly regardless of welcome/lens state!).
    pub(super) fn render_pii_shield_popover(&mut self, ui: &mut egui::Ui, p: &Palette) {
        if !self.show_pii_popover {
            return;
        }
        Frame::NONE
                .fill(p.card_elevated)
                .corner_radius(CornerRadius::same(10))
                .stroke(Stroke::new(1.0_f32, p.accent))
                .inner_margin(Margin::symmetric(10, 7))
                .show(ui, |ui| {
                    ui.vertical(|ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            let on = self.orch.pii_shield_enabled();
                            pill_badge(
                                ui,
                                p,
                                if on { "脱敏盾已开启 (0-Token)" } else { "脱敏盾未开启" },
                                if on { Tone::Success } else { Tone::Neutral },
                            );
                            ui.label(
                                RichText::new(format!("本地已保护 {} 项机密实体（绝不上云）", self.orch.pii_mapped_count()))
                                    .color(p.fg_muted)
                                    .size(10.8),
                            );
                            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                if btn_ghost(ui, p, "×").clicked() {
                                    self.show_pii_popover = false;
                                }
                                let toggle_lbl = if on { "关闭脱敏" } else { "立即开启" };
                                if btn_accent(ui, p, toggle_lbl).clicked() {
                                    self.orch.set_pii_shield_enabled(!on);
                                    self.set_toast(if !on {
                                        "隐私脱敏盾已开启：身份证/手机/银行卡/金额与自定义实体自动脱敏并本地无损还原"
                                    } else {
                                        "隐私脱敏盾已关闭"
                                    });
                                }
                            });
                        });
                        ui.add_space(5.0);
                        ui.horizontal(|ui| {
                            studio_text_input(
                                ui,
                                p,
                                &mut self.pii_custom_terms_input,
                                "自定义机密词（逗号分隔，如：星辰科技有限公司, 张三, 秘密代号X）...",
                                false,
                                (ui.available_width() - 78.0).max(160.0),
                            );
                            if btn_secondary(ui, p, "应用词表").clicked() {
                                self.orch.set_pii_custom_terms(&self.pii_custom_terms_input);
                                self.orch.set_pii_shield_enabled(true);
                                self.set_toast("已更新本地自定义脱敏词表并开启保护");
                            }
                        });
                    });
                });
        ui.add_space(4.0);
    }

    /// 3. Adaptive Profession Right-Pane Canvas (Redline 红蓝对照 · Storyboard 分镜 & Moodboard · Decision Matrix)
    pub(super) fn render_adaptive_right_canvas(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        p: &Palette,
        pane_w: f32,
        pane_h: f32,
    ) {
        let prof = self.orch.resolved_profession();
        let scroll_h = (pane_h - 90.0).max(160.0);
        Frame::NONE
            .inner_margin(Margin { left: 14, right: 14, top: 8, bottom: 10 })
            .show(ui, |ui| {
                ui.set_width((pane_w - 28.0).max(180.0));
                match self.right_canvas_mode {
                    WorkspaceCanvasKind::RedlineDoc => {
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
                            pill_badge(ui, p, "Redline 红蓝修订对照", Tone::Brand);
                            if btn_secondary(ui, p, "载入最新 AI 稿为新版").clicked() {
                                if let Some(last_ai) = self
                                    .orch
                                    .store
                                    .list_messages(COORDINATOR_SESSION_ID, true, 40)
                                    .into_iter()
                                    .rev()
                                    .find(|m| m.role == "assistant" && m.id != "msg_welcome_0")
                                {
                                    if self.redline_old_text.trim().is_empty() {
                                        self.redline_old_text = self.redline_new_text.clone();
                                    }
                                    self.redline_new_text = last_ai.content;
                                    self.set_toast("已将最新 AI 输出载入 Redline 新版区");
                                } else {
                                    self.set_toast("暂无可载入的 AI 回复");
                                }
                            }
                            if btn_ghost(ui, p, "设新版为底稿").clicked() {
                                self.redline_old_text = self.redline_new_text.clone();
                                self.set_toast("已将当前新版锁定为对比底稿 (V1)");
                            }
                            if btn_accent(ui, p, "导出 HTML/PDF")
                                .on_hover_text("生成带精美排版的独立 HTML5 文档，浏览器按 Ctrl+P 即可存高清 PDF")
                                .clicked()
                            {
                                let body = if self.redline_new_text.trim().is_empty() {
                                    &self.redline_old_text
                                } else {
                                    &self.redline_new_text
                                };
                                match self.orch.export_artifact_as_html(&format!("{}-交付稿", prof.name), body) {
                                    Ok(path) => {
                                        let _ = reveal_in_file_manager(std::path::Path::new(&path));
                                        self.set_toast(format!("已导出排版交付稿：{}", path));
                                    }
                                    Err(e) => self.set_toast(e.to_string()),
                                }
                            }
                        });
                        ui.add_space(6.0);
                        egui::ScrollArea::vertical()
                            .id_salt("v3_redline_scroll")
                            .max_height(scroll_h)
                            .show(ui, |ui| {
                                ui.columns(2, |cols| {
                                    cols[0].label(RichText::new("旧版底稿 (V1)").color(p.fg_muted).strong().size(11.0));
                                    cols[0].add_space(3.0);
                                    Frame::NONE
                                        .fill(p.input_bg)
                                        .corner_radius(CornerRadius::same(8))
                                        .stroke(Stroke::new(1.0_f32, p.border))
                                        .inner_margin(Margin::symmetric(8, 6))
                                        .show(&mut cols[0], |ui| {
                                            ui.add(
                                                egui::TextEdit::multiline(&mut self.redline_old_text)
                                                    .frame(false)
                                                    .desired_rows(4)
                                                    .desired_width(f32::INFINITY)
                                                    .font(egui::FontId::proportional(11.4))
                                                    .hint_text("粘贴或拖入 .docx 原始合同 / 剧本初稿..."),
                                            );
                                        });
                                    cols[1].label(RichText::new("AI 修订版 (V2)").color(p.fg_muted).strong().size(11.0));
                                    cols[1].add_space(3.0);
                                    Frame::NONE
                                        .fill(p.input_bg)
                                        .corner_radius(CornerRadius::same(8))
                                        .stroke(Stroke::new(1.0_f32, p.border))
                                        .inner_margin(Margin::symmetric(8, 6))
                                        .show(&mut cols[1], |ui| {
                                            ui.add(
                                                egui::TextEdit::multiline(&mut self.redline_new_text)
                                                    .frame(false)
                                                    .desired_rows(4)
                                                    .desired_width(f32::INFINITY)
                                                    .font(egui::FontId::proportional(11.4))
                                                    .hint_text("点击上方「载入最新 AI 稿」自动比对增删红蓝线..."),
                                            );
                                        });
                                });
                                ui.add_space(8.0);
                                hairline_divider(ui, p);
                                ui.add_space(6.0);
                                let lines = compute_redline_lines(&self.redline_old_text, &self.redline_new_text);
                                if lines.is_empty() {
                                    ui.label(
                                        RichText::new("拖入 .docx / 粘贴原文并载入 AI 修订稿，此处自动渲染逐段红蓝增删对照，支持点选某行一键发批注精修。")
                                            .color(p.fg_subtle)
                                            .size(11.6),
                                    );
                                } else {
                                    for (idx, rl) in lines.iter().enumerate() {
                                        let (bg, fg, prefix) = match rl.kind {
                                            RedlineKind::Keep => (Color32::TRANSPARENT, p.fg_muted, "  "),
                                            RedlineKind::Del => (p.diff_del_bg, p.diff_del_fg, "- "),
                                            RedlineKind::Add => (p.diff_add_bg, p.diff_add_fg, "+ "),
                                        };
                                        Frame::NONE
                                            .fill(bg)
                                            .corner_radius(CornerRadius::same(6))
                                            .inner_margin(Margin::symmetric(8, 5))
                                            .show(ui, |ui| {
                                                let row_w = ui.available_width();
                                                ui.horizontal_top(|ui| {
                                                    let txt_w = if rl.kind != RedlineKind::Keep {
                                                        (row_w - 52.0).max(120.0)
                                                    } else {
                                                        row_w
                                                    };
                                                    ui.allocate_ui_with_layout(
                                                        Vec2::new(txt_w, 16.0),
                                                        egui::Layout::top_down(Align::Min),
                                                        |ui| {
                                                            ui.add(
                                                                egui::Label::new(
                                                                    RichText::new(format!("{}{}", prefix, rl.text))
                                                                        .color(fg)
                                                                        .size(11.3),
                                                                )
                                                                .wrap(),
                                                            );
                                                        },
                                                    );
                                                    if rl.kind != RedlineKind::Keep {
                                                        ui.with_layout(egui::Layout::right_to_left(Align::Min), |ui| {
                                                            if btn_ghost(ui, p, "批注").clicked() {
                                                                self.chat_input = format!(
                                                                    "[Redline 第{}行批注] 针对「{}」：",
                                                                    idx + 1,
                                                                    truncate_chars(&rl.text, 36)
                                                                );
                                                                self.set_toast("已带入主输入框，补充意见按 Enter 精修");
                                                            }
                                                        });
                                                    }
                                                });
                                            });
                                        ui.add_space(4.0);
                                    }
                                }
                            });
                    }
                    WorkspaceCanvasKind::Storyboard => {
                        let mb = self.orch.list_moodboard_images();
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
                            pill_badge(ui, p, "分镜表 & 视觉参考墙 (Moodboard)", Tone::Brand);
                            if btn_secondary(ui, p, "+ 贴参考图").clicked() {
                                if let Some(file) = rfd::FileDialog::new()
                                    .add_filter("Images", &["png", "jpg", "jpeg", "webp"])
                                    .pick_file()
                                {
                                    match load_image_attachment(&file, None) {
                                        Ok(att) => {
                                            let n = self.orch.add_moodboard_image(att);
                                            self.set_toast(format!("已钉入视觉参考墙（共 {} 张，输入 @moodboard 一键引用）", n));
                                        }
                                        Err(e) => self.set_toast(e.to_string()),
                                    }
                                }
                            }
                            if btn_ghost(ui, p, "剪贴板钉图").clicked() {
                                match paste_clipboard_image_attachment(&self.orch.workspace_dir()) {
                                    Ok(att) => {
                                        let n = self.orch.add_moodboard_image(att);
                                        self.set_toast(format!("已从剪贴板钉入参考墙（共 {} 张）", n));
                                    }
                                    Err(e) => self.set_toast(e.to_string()),
                                }
                            }
                            if !mb.is_empty() && btn_accent(ui, p, "插入 @moodboard").clicked() {
                                if !self.chat_input.contains("@moodboard") {
                                    self.chat_input.push_str(" @moodboard ");
                                }
                                self.set_toast("已插入 @moodboard，发送时将自动携带全部视觉参考图！");
                            }
                        });
                        ui.add_space(6.0);
                        if !mb.is_empty() {
                            ui.horizontal_wrapped(|ui| {
                                let mut rm = None;
                                for (idx, img) in mb.iter().enumerate() {
                                    pill_badge(
                                        ui,
                                        p,
                                        &format!("参考#{} {} ({}x{})", idx + 1, truncate_chars(&img.label, 12), img.width, img.height),
                                        Tone::Purple,
                                    );
                                    if btn_ghost(ui, p, "×").clicked() {
                                        rm = Some(idx);
                                    }
                                }
                                if let Some(i) = rm {
                                    self.orch.remove_moodboard_image(i);
                                }
                            });
                            ui.add_space(6.0);
                        }
                        hairline_divider(ui, p);
                        ui.add_space(6.0);
                        let latest_ai = self
                            .orch
                            .store
                            .list_messages(COORDINATOR_SESSION_ID, true, 30)
                            .into_iter()
                            .rev()
                            .find(|m| m.role == "assistant" && m.id != "msg_welcome_0");
                        egui::ScrollArea::vertical()
                            .id_salt("v3_storyboard_scroll")
                            .max_height((scroll_h - 48.0).max(120.0))
                            .show(ui, |ui| {
                                if let Some(msg) = latest_ai {
                                    if let Some((headers, rows)) = extract_markdown_table(&msg.content) {
                                        for (r_idx, row) in rows.iter().enumerate() {
                                            Frame::NONE
                                                .fill(p.card)
                                                .corner_radius(CornerRadius::same(10))
                                                .stroke(Stroke::new(1.0_f32, p.border))
                                                .inner_margin(Margin::symmetric(10, 7))
                                                .show(ui, |ui| {
                                                    ui.vertical(|ui| {
                                                        ui.set_width(ui.available_width());
                                                        ui.horizontal(|ui| {
                                                            pill_badge(ui, p, &format!("#{}", r_idx + 1), Tone::Brand);
                                                            ui.label(
                                                                RichText::new(row.first().map(String::as_str).unwrap_or(""))
                                                                    .color(p.fg)
                                                                    .strong()
                                                                    .size(12.0),
                                                            );
                                                            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                                                if btn_ghost(ui, p, "改此镜").clicked() {
                                                                    self.chat_input = format!(
                                                                        "请仅优化分镜表第 {} 项（{}）：",
                                                                        r_idx + 1,
                                                                        truncate_chars(row.get(1).or(row.first()).map(String::as_str).unwrap_or(""), 24)
                                                                    );
                                                                }
                                                            });
                                                        });
                                                        for (ci, cell) in row.iter().enumerate().skip(1) {
                                                            if !cell.is_empty() {
                                                                let hk = headers.get(ci).map(String::as_str).unwrap_or("");
                                                                ui.label(
                                                                    RichText::new(format!("· {}：{}", hk, cell))
                                                                        .color(p.fg_muted)
                                                                        .size(11.0),
                                                                );
                                                            }
                                                        }
                                                    });
                                                });
                                            ui.add_space(5.0);
                                        }
                                    } else {
                                        ui.label(
                                            RichText::new("当 AI 输出含 Markdown 分镜表（如 镜号 | 景别 | 画面 | 台词 | 时长）时，此处自动渲染为逐镜卡片并支持一键单镜精修。")
                                                .color(p.fg_subtle)
                                                .size(11.6),
                                        );
                                    }
                                } else {
                                    ui.label(
                                        RichText::new("分镜与视觉参考墙已就绪：可先钉入参考剧照，或在左侧输入视频/创意主题生成结构化分镜卡片。")
                                            .color(p.fg_subtle)
                                            .size(11.6),
                                    );
                                }
                            });
                    }
                    WorkspaceCanvasKind::DecisionMatrix | WorkspaceCanvasKind::ChecklistBoard => {
                        let (ra, _, rb, _) = &prof.adversarial_pair;
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
                            pill_badge(ui, p, prof.canvas_kind.label(), Tone::Brand);
                            if btn_accent(ui, p, &format!("⚔ 启动红蓝圆桌 ({} vs {})", truncate_chars(ra, 5), truncate_chars(rb, 5))).clicked() {
                                let topic = if self.chat_input.trim().is_empty() {
                                    format!("针对当前「{}」议题展开双视角深度对抗评审", prof.name)
                                } else {
                                    std::mem::take(&mut self.chat_input)
                                };
                                match self.orch.launch_adversarial_roundtable(&topic) {
                                    Ok(_) => self.set_toast(format!("已启动红蓝对抗圆桌：{} vs {}（可在受管会话池查看）", ra, rb)),
                                    Err(e) => self.set_toast(format!("启动失败: {}", e)),
                                }
                                ctx.request_repaint();
                            }
                        });
                        ui.add_space(6.0);
                        hairline_divider(ui, p);
                        ui.add_space(6.0);
                        let latest_ai = self
                            .orch
                            .store
                            .list_messages(COORDINATOR_SESSION_ID, true, 30)
                            .into_iter()
                            .rev()
                            .find(|m| m.role == "assistant" && m.id != "msg_welcome_0");
                        egui::ScrollArea::vertical()
                            .id_salt("v3_matrix_scroll")
                            .max_height((scroll_h - 16.0).max(120.0))
                            .show(ui, |ui| {
                                if let Some(msg) = latest_ai {
                                    if let Some((headers, rows)) = extract_markdown_table(&msg.content) {
                                        for (r_idx, row) in rows.iter().enumerate() {
                                            let joined = row.join(" ");
                                            let tone = if joined.contains("高危") || joined.contains("高风险") || joined.contains("P0") || joined.contains("红线") {
                                                Tone::Danger
                                            } else if joined.contains("中危") || joined.contains("留意") || joined.contains("P1") || joined.contains("待核") {
                                                Tone::Warning
                                            } else {
                                                Tone::Success
                                            };
                                            let border_c = match tone {
                                                Tone::Danger => p.danger,
                                                Tone::Warning => p.warning,
                                                _ => p.border,
                                            };
                                            Frame::NONE
                                                .fill(p.card)
                                                .corner_radius(CornerRadius::same(10))
                                                .stroke(Stroke::new(1.0_f32, border_c))
                                                .inner_margin(Margin::symmetric(10, 7))
                                                .show(ui, |ui| {
                                                    ui.vertical(|ui| {
                                                        ui.set_width(ui.available_width());
                                                        ui.horizontal(|ui| {
                                                            pill_badge(ui, p, &format!("#{}", r_idx + 1), tone);
                                                            ui.label(RichText::new(row.first().map(String::as_str).unwrap_or("")).color(p.fg).strong().size(11.8));
                                                        });
                                                        for (ci, cell) in row.iter().enumerate().skip(1) {
                                                            if !cell.is_empty() {
                                                                let hk = headers.get(ci).map(String::as_str).unwrap_or("");
                                                                ui.label(RichText::new(format!("· {}：{}", hk, cell)).color(p.fg_muted).size(11.0));
                                                            }
                                                        }
                                                    });
                                                });
                                            ui.add_space(5.0);
                                        }
                                    } else {
                                        ui.label(
                                            RichText::new("决策矩阵与交付看板已就绪：AI 输出表格或红蓝对抗评审结果后，将自动按高危/中危/稳健分级卡片呈现。")
                                                .color(p.fg_subtle)
                                                .size(11.6),
                                        );
                                    }
                                } else {
                                    ui.label(
                                        RichText::new("点击上方「⚔ 启动红蓝圆桌」或在左侧输入分析议题，此处实时渲染风险评级矩阵与检查清单。")
                                            .color(p.fg_subtle)
                                            .size(11.6),
                                    );
                                }
                            });
                    }
                    WorkspaceCanvasKind::CodeDiff => {}
                }
            });
    }
}
