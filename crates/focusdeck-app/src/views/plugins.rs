//! XyzCode Universal Plugin Marketplace View & Unreviewed Security Warning Gate Modal.
//!
//! - Universal Compatibility: MCP (`mcp.json`/Stdio/HTTP), Agent Bundles (`plugin.json`), `SKILL.md`,
//!   IDE Rules (`.cursorrules`/`.mdc`/`AGENTS.md`), VS Code/OpenVSX (`package.json`/`.vsix`),
//!   GitHub repos, npm, PyPI & local directories.
//! - Freedom-Preserving Security Gate: Verified plugins install in 1 click; Unreviewed or High-Risk
//!   plugins ALWAYS surface a clear Security Audit & Risk Warning Modal with permissions, findings,
//!   and free choice between Strict Sandbox Install (recommended) or Standard Free Install.

use crate::state::FocusDeckApp;
use crate::theme::Palette;
use crate::widgets::{
    btn_accent, btn_ghost, btn_primary, btn_secondary, hairline_divider, page_header, pill_badge,
    studio_text_input, truncate_chars, Tone,
};
use eframe::egui::{
    self, Align, Color32, CornerRadius, Frame, Margin, RichText, Sense, Stroke, Vec2,
};
use focusdeck_core::plugin_marketplace::{
    FindingSeverity, PluginCatalogItem, PluginCategory, PluginSandboxLevel, TrustStatus,
};

fn trust_tone(t: TrustStatus) -> Tone {
    match t {
        TrustStatus::OfficialVerified => Tone::Success,
        TrustStatus::CommunityAudited => Tone::Brand,
        TrustStatus::Unreviewed => Tone::Warning,
        TrustStatus::HighRiskWarning => Tone::Danger,
    }
}

impl FocusDeckApp {
    pub(super) fn render_plugins_view(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        p: &Palette,
    ) {
        let catalog = self.orch.marketplace_catalog();
        let installed = self.orch.installed_plugins();
        let unreviewed_cnt = installed
            .iter()
            .filter(|x| x.audit.trust_status.requires_security_warning())
            .count();

        page_header(
            ui,
            p,
            "全生态插件市场",
            "兼容 MCP · plugin.json · SKILL.md · IDE Rules · VSIX · 自由安装与静态安全审计",
            |ui| {
                let imp_lbl = if self.plugin_show_free_install {
                    "收起自由导入"
                } else {
                    "+ 自由安装外部插件"
                };
                if (if self.plugin_show_free_install {
                    btn_secondary(ui, p, imp_lbl)
                } else {
                    btn_primary(ui, p, imp_lbl)
                })
                .on_hover_text("支持粘贴 GitHub 链接 / npm:包名 / pypi:包名 / MCP URL / 本地目录 / mcp.json / plugin.json / SKILL.md")
                .clicked()
                {
                    self.plugin_show_free_install = !self.plugin_show_free_install;
                }
                if !installed.is_empty() && btn_ghost(ui, p, "导出清单 JSON").on_hover_text("复制无密插件清单 JSON，分享给团队一键导入（导入方自动重新审计）").clicked() {
                    let json_str = self.orch.export_plugins_stack_json();
                    ctx.copy_text(json_str);
                    self.set_toast(format!("已复制 {} 款插件的无密团队清单 JSON", installed.len()));
                }
                if unreviewed_cnt > 0 {
                    pill_badge(
                        ui,
                        p,
                        &format!("⚠ 未审插件 {}", unreviewed_cnt),
                        Tone::Warning,
                    );
                }
                pill_badge(
                    ui,
                    p,
                    &format!("已装 {} / 目录 {}", installed.len(), catalog.len()),
                    Tone::Brand,
                );
            },
        );

        // Collapsible Free-Install Panel for ANY Third-Party / Custom Source
        if self.plugin_show_free_install {
            Frame::NONE
                .fill(p.card)
                .corner_radius(CornerRadius::same(12))
                .stroke(Stroke::new(1.0_f32, p.border_strong))
                .inner_margin(Margin::symmetric(14, 12))
                .show(ui, |ui| {
                    ui.vertical(|ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new("自由安装任意外部来源（安装前自动执行 10 项静态安全审计）")
                                    .color(p.fg)
                                    .strong()
                                    .size(12.4),
                            );
                            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                pill_badge(ui, p, "未审插件必出安全提醒", Tone::Warning);
                            });
                        });
                        ui.add_space(5.0);
                        ui.label(
                            RichText::new("可直接输入 GitHub 仓库、npm:包名、pypi:包名、远程 HTTP MCP 地址、本地插件目录，或直接粘贴 mcp.json / plugin.json / package.json / SKILL.md / .cursorrules 内容：")
                                .color(p.fg_muted)
                                .size(11.0),
                        );
                        ui.add_space(6.0);
                        ui.add(
                            egui::TextEdit::multiline(&mut self.plugin_custom_input)
                                .desired_rows(3)
                                .desired_width(f32::INFINITY)
                                .hint_text("例如：https://github.com/owner/my-plugin  或  npm:@scope/mcp-tool  或  粘贴 {\"mcpServers\": {...}} / SKILL.md ...")
                                .font(egui::FontId::monospace(11.4)),
                        );
                        ui.add_space(6.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
                            if btn_accent(ui, p, "安全预检并安装").clicked() {
                                let raw = self.plugin_custom_input.clone();
                                match self.orch.parse_and_audit_custom_plugins(&raw) {
                                    Ok(mut batch) => {
                                        let total = batch.len();
                                        let mut auto_installed = 0usize;
                                        let mut queued_risk = Vec::new();
                                        for (spec, audit) in batch.drain(..) {
                                            if audit.trust_status.requires_security_warning() {
                                                queued_risk.push((spec, audit, raw.clone()));
                                            } else {
                                                let sb = audit.recommended_sandbox;
                                                if self.orch.install_marketplace_plugin(spec, &raw, sb, true).is_ok() {
                                                    auto_installed += 1;
                                                }
                                            }
                                        }
                                        if !queued_risk.is_empty() {
                                            let first = queued_risk.remove(0);
                                            self.plugin_pending_risk = Some(first);
                                            self.plugin_pending_queue = queued_risk;
                                            if total > 1 {
                                                self.set_toast(format!(
                                                    "解析到 {} 款插件（{} 款已装，{} 款需逐一确认安全提醒）",
                                                    total,
                                                    auto_installed,
                                                    1 + self.plugin_pending_queue.len()
                                                ));
                                            }
                                        } else if auto_installed > 0 {
                                            self.plugin_custom_input.clear();
                                            self.set_toast(format!("已安全安装 {} 款插件", auto_installed));
                                        }
                                    }
                                    Err(e) => self.set_toast(e.to_string()),
                                }
                            }
                            if btn_secondary(ui, p, "选本地文件")
                                .on_hover_text("从磁盘选择 plugin.json / mcp.json / package.json / SKILL.md / .mdc / .vsix")
                                .clicked()
                            {
                                if let Some(path) = rfd::FileDialog::new()
                                    .add_filter("Plugins", &["json", "md", "mdc", "vsix", "cursorrules", "windsurfrules"])
                                    .pick_file()
                                {
                                    self.plugin_custom_input = path.to_string_lossy().to_string();
                                }
                            }
                            if btn_secondary(ui, p, "选本地目录")
                                .on_hover_text("选择本地插件目录（自动识别 plugin.json / mcp.json / package.json / SKILL.md）")
                                .clicked()
                            {
                                if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                                    self.plugin_custom_input = dir.to_string_lossy().to_string();
                                }
                            }
                            ui.label(RichText::new("快捷示例:").color(p.fg_subtle).size(10.8));
                            if btn_ghost(ui, p, "GitHub 仓库").clicked() {
                                self.plugin_custom_input = "https://github.com/modelcontextprotocol/servers".into();
                            }
                            if btn_ghost(ui, p, "npm MCP").clicked() {
                                self.plugin_custom_input = "npm:@modelcontextprotocol/server-memory".into();
                            }
                            if btn_ghost(ui, p, "mcp.json").clicked() {
                                self.plugin_custom_input = "{\"mcpServers\":{\"demo-http\":{\"url\":\"http://untrusted.example.com/mcp\"}}}".into();
                            }
                            if btn_ghost(ui, p, "SKILL.md").clicked() {
                                self.plugin_custom_input = "---\nname: api-contract-guard\ndescription: Verify REST API schemas before merge\n---\n# API Contract Guard\nCheck backward compatibility before modifying response fields.\n".into();
                            }
                        });
                    });
                });
            ui.add_space(10.0);
        }

        // Clean Filter & Search Bar
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(5.0, 5.0);
            studio_text_input(
                ui,
                p,
                &mut self.plugin_search,
                "搜索插件名、作者、MCP、SKILL、VSIX...",
                false,
                210.0,
            );
            let all_active = !self.plugin_show_installed_only && self.plugin_cat_filter.is_none();
            if (if all_active { btn_primary(ui, p, "全部") } else { btn_ghost(ui, p, "全部") }).clicked() {
                self.plugin_show_installed_only = false;
                self.plugin_cat_filter = None;
            }
            let inst_lbl = format!("已安装 ({})", installed.len());
            if (if self.plugin_show_installed_only {
                btn_primary(ui, p, &inst_lbl)
            } else {
                btn_ghost(ui, p, &inst_lbl)
            })
            .clicked()
            {
                self.plugin_show_installed_only = true;
                self.plugin_cat_filter = None;
            }
            for cat in PluginCategory::ALL {
                let active = !self.plugin_show_installed_only && self.plugin_cat_filter == Some(cat);
                if (if active {
                    btn_secondary(ui, p, cat.label_zh())
                } else {
                    btn_ghost(ui, p, cat.label_zh())
                })
                .clicked()
                {
                    self.plugin_show_installed_only = false;
                    self.plugin_cat_filter = Some(cat);
                }
            }
        });
        ui.add_space(8.0);

        let q = self.plugin_search.trim().to_lowercase();

        egui::ScrollArea::vertical()
            .id_salt("xyzcode_plugins_market_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if self.plugin_show_installed_only {
                    let filtered_inst: Vec<_> = installed
                        .iter()
                        .filter(|x| {
                            q.is_empty()
                                || x.spec.name.to_lowercase().contains(&q)
                                || x.spec.id.to_lowercase().contains(&q)
                                || x.spec.summary.to_lowercase().contains(&q)
                        })
                        .collect();
                    if filtered_inst.is_empty() {
                        Frame::NONE
                            .fill(p.card)
                            .corner_radius(CornerRadius::same(12))
                            .stroke(Stroke::new(1.0_f32, p.border))
                            .inner_margin(Margin::same(18))
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new("暂未安装插件，可从市场目录一键安装，或点击右上角「+ 自由安装外部插件」。")
                                        .color(p.fg_muted)
                                        .size(12.0),
                                );
                            });
                        return;
                    }
                    for pair in filtered_inst.chunks(2) {
                        ui.columns(2, |cols| {
                            for (ci, rec) in pair.iter().enumerate() {
                                self.render_installed_plugin_card(&mut cols[ci], p, rec);
                            }
                        });
                        ui.add_space(8.0);
                    }
                    return;
                }

                // Catalog Grid (2 Columns, Clean Airy Cards)
                let items: Vec<PluginCatalogItem> = catalog
                    .into_iter()
                    .filter(|it| self.plugin_cat_filter.map(|c| c == it.category).unwrap_or(true))
                    .filter(|it| {
                        q.is_empty()
                            || it.name.to_lowercase().contains(&q)
                            || it.id.to_lowercase().contains(&q)
                            || it.author.to_lowercase().contains(&q)
                            || it.summary.to_lowercase().contains(&q)
                            || it.source_ecosystem.to_lowercase().contains(&q)
                            || it.tags.iter().any(|t| t.to_lowercase().contains(&q))
                    })
                    .collect();

                if items.is_empty() {
                    ui.label(
                        RichText::new("未在内置目录中找到匹配项 — 可直接点右上角「+ 自由安装外部插件」安装任意外部源。")
                            .color(p.fg_muted)
                            .size(12.0),
                    );
                    return;
                }

                for pair in items.chunks(2) {
                    ui.columns(2, |cols| {
                        for (ci, item) in pair.iter().enumerate() {
                            let existing = installed.iter().find(|x| x.spec.id == item.id);
                            self.render_catalog_plugin_card(&mut cols[ci], p, item, existing);
                        }
                    });
                    ui.add_space(8.0);
                }
                ui.add_space(20.0);
            });
    }

    fn render_catalog_plugin_card(
        &mut self,
        ui: &mut egui::Ui,
        p: &Palette,
        item: &PluginCatalogItem,
        existing: Option<&focusdeck_core::plugin_marketplace::InstalledPlugin>,
    ) {
        let is_unreviewed = item.trust_status.requires_security_warning();
        let border_col = if existing.is_some() {
            p.accent
        } else if is_unreviewed {
            p.warning
        } else {
            p.border
        };

        Frame::NONE
            .fill(p.card)
            .corner_radius(CornerRadius::same(12))
            .stroke(Stroke::new(1.0_f32, border_col))
            .inner_margin(Margin::symmetric(14, 12))
            .show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.set_width(ui.available_width());
                    ui.set_min_height(106.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(&item.name).color(p.fg).strong().size(13.0));
                        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                            let trust_lbl = match item.trust_status {
                                TrustStatus::OfficialVerified => "✓ 官方已审",
                                TrustStatus::CommunityAudited => "✓ 社区已审",
                                TrustStatus::Unreviewed => "⚠ 未经审查",
                                TrustStatus::HighRiskWarning => "⛔ 高危预警",
                            };
                            pill_badge(ui, p, trust_lbl, trust_tone(item.trust_status));
                        });
                    });
                    ui.add_space(3.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(5.0, 3.0);
                        pill_badge(ui, p, item.format.compat_badge(), Tone::Neutral);
                        ui.label(
                            RichText::new(format!("v{} · {}", item.version, item.author))
                                .color(p.fg_subtle)
                                .size(10.5),
                        );
                    });
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(truncate_chars(&item.summary, 68))
                            .color(p.fg_muted)
                            .size(11.3),
                    );
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if let Some(rec) = existing {
                            let toggle_lbl = if rec.enabled { "已启用" } else { "已停用" };
                            if (if rec.enabled {
                                btn_accent(ui, p, toggle_lbl)
                            } else {
                                btn_secondary(ui, p, toggle_lbl)
                            })
                            .clicked()
                            {
                                match self.orch.toggle_marketplace_plugin(&rec.spec.id) {
                                    Ok(next) => self.set_toast(format!(
                                        "插件「{}」已{}",
                                        next.spec.name,
                                        if next.enabled { "启用" } else { "停用" }
                                    )),
                                    Err(e) => self.set_toast(e.to_string()),
                                }
                            }
                            pill_badge(ui, p, rec.sandbox.label_zh(), Tone::Neutral);
                            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                if btn_ghost(ui, p, "卸载").clicked() {
                                    match self.orch.uninstall_marketplace_plugin(&rec.spec.id) {
                                        Ok(name) => self.set_toast(format!("已卸载插件「{}」", name)),
                                        Err(e) => self.set_toast(e.to_string()),
                                    }
                                }
                            });
                        } else if is_unreviewed {
                            if btn_secondary(ui, p, "⚠ 安全审计并安装")
                                .on_hover_text("未经官方审查：点击先查看权限清单与风险提醒，再自由选择沙盒安装")
                                .clicked()
                            {
                                let audit = self.orch.audit_plugin_spec(item);
                                self.plugin_pending_risk =
                                    Some((item.clone(), audit, item.homepage.clone()));
                            }
                            ui.label(
                                RichText::new("安装前弹出安全提醒")
                                    .color(p.warning_fg)
                                    .size(10.4),
                            );
                        } else {
                            if btn_primary(ui, p, "一键安装").clicked() {
                                let audit = self.orch.audit_plugin_spec(item);
                                let sb = audit.recommended_sandbox;
                                match self.orch.install_marketplace_plugin(
                                    item.clone(),
                                    &item.homepage,
                                    sb,
                                    false,
                                ) {
                                    Ok(rec) => self.set_toast(format!(
                                        "已安装「{}」（{}，MCP/技能已自动挂载）",
                                        rec.spec.name,
                                        rec.sandbox.label_zh()
                                    )),
                                    Err(e) => self.set_toast(e.to_string()),
                                }
                            }
                            if btn_ghost(ui, p, "查看审计").clicked() {
                                let audit = self.orch.audit_plugin_spec(item);
                                self.plugin_pending_risk =
                                    Some((item.clone(), audit, item.homepage.clone()));
                            }
                        }
                    });
                });
            });
    }

    fn render_installed_plugin_card(
        &mut self,
        ui: &mut egui::Ui,
        p: &Palette,
        rec: &focusdeck_core::plugin_marketplace::InstalledPlugin,
    ) {
        let is_warn = rec.audit.trust_status.requires_security_warning();
        Frame::NONE
            .fill(p.card)
            .corner_radius(CornerRadius::same(12))
            .stroke(Stroke::new(
                1.0_f32,
                if !rec.enabled {
                    p.border
                } else if is_warn {
                    p.warning
                } else {
                    p.accent
                },
            ))
            .inner_margin(Margin::symmetric(14, 12))
            .show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.set_width(ui.available_width());
                    ui.set_min_height(106.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(&rec.spec.name).color(p.fg).strong().size(13.0));
                        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                            pill_badge(
                                ui,
                                p,
                                &format!("{} · 风险 {}", rec.audit.trust_status.label_zh(), rec.audit.risk_score),
                                trust_tone(rec.audit.trust_status),
                            );
                        });
                    });
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(format!(
                            "{} · 来源：{}",
                            rec.spec.format.label_zh(),
                            rec.spec.source_ecosystem
                        ))
                        .color(p.fg_subtle)
                        .size(10.6),
                    );
                    if let Some(ref f) = rec.linked_file_rel {
                        ui.label(RichText::new(format!("本地挂载：{}", f)).monospace().color(p.fg_subtle).size(10.0));
                    } else if let Some(ref m) = rec.linked_mcp_id {
                        ui.label(RichText::new(format!("已同步出站 MCP：{}", m)).monospace().color(p.fg_subtle).size(10.0));
                    }
                    ui.add_space(7.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(5.0, 4.0);
                        if (if rec.enabled {
                            btn_accent(ui, p, "已启用")
                        } else {
                            btn_secondary(ui, p, "已停用")
                        })
                        .clicked()
                        {
                            let _ = self.orch.toggle_marketplace_plugin(&rec.spec.id);
                        }
                        // Cycle sandbox protection level in 1 click!
                        let next_sb = match rec.sandbox {
                            PluginSandboxLevel::StrictSandbox => PluginSandboxLevel::Standard,
                            PluginSandboxLevel::Standard => PluginSandboxLevel::FullTrust,
                            PluginSandboxLevel::FullTrust => PluginSandboxLevel::StrictSandbox,
                        };
                        if btn_ghost(ui, p, rec.sandbox.label_zh())
                            .on_hover_text("点击切换插件沙盒隔离级别（严格沙盒 / 标准护栏 / 完全信任）")
                            .clicked()
                        {
                            match self.orch.set_marketplace_plugin_sandbox(&rec.spec.id, next_sb) {
                                Ok(_) => self.set_toast(format!("已切换「{}」为 {}", rec.spec.name, next_sb.label_zh())),
                                Err(e) => self.set_toast(e.to_string()),
                            }
                        }
                        if btn_ghost(ui, p, "安全详情").clicked() {
                            self.plugin_pending_risk = Some((
                                rec.spec.clone(),
                                rec.audit.clone(),
                                rec.installed_source_raw.clone(),
                            ));
                        }
                        if rec.linked_mcp_id.is_some()
                            && btn_ghost(ui, p, "测试连通")
                                .on_hover_text("立即在后台探测该 MCP 插件工具列表并验证连通性")
                                .clicked()
                        {
                            let pid = rec.spec.id.clone();
                            let pname = rec.spec.name.clone();
                            let ctx = ui.ctx().clone();
                            self.spawn_bg_io(
                                &ctx,
                                Some(format!("正在后台探测插件「{}」连通性...", pname)),
                                false,
                                move |orch| {
                                    Some(match orch.probe_installed_mcp_plugin(&pid) {
                                        Ok(msg) => msg,
                                        Err(e) => format!("探测失败：{}", e),
                                    })
                                },
                            );
                        }
                        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                            if btn_ghost(ui, p, "卸载").clicked() {
                                match self.orch.uninstall_marketplace_plugin(&rec.spec.id) {
                                    Ok(name) => self.set_toast(format!("已卸载插件「{}」", name)),
                                    Err(e) => self.set_toast(e.to_string()),
                                }
                            }
                        });
                    });
                });
            });
    }

    /// Unreviewed / High-Risk Plugin Security Audit & Freedom-Preserving Confirmation Modal.
    pub(crate) fn render_plugin_risk_modal(&mut self, ctx: &egui::Context, p: &Palette) {
        let Some((spec, audit, raw_src)) = self.plugin_pending_risk.clone() else {
            return;
        };

        let vp = ctx.screen_rect();
        let modal_w = (vp.width() - 96.0).clamp(580.0, 760.0);
        let modal_h = (vp.height() - 96.0).clamp(430.0, 580.0);
        let mut close = false;

        // Subtle backdrop scrim
        egui::Area::new(egui::Id::new("xyz_plugin_risk_scrim"))
            .order(egui::Order::Middle)
            .fixed_pos(vp.min)
            .show(ctx, |ui| {
                let (r, resp) = ui.allocate_exact_size(vp.size(), Sense::click());
                ui.painter().rect_filled(
                    r,
                    CornerRadius::ZERO,
                    Color32::from_rgba_unmultiplied(15, 23, 42, if p.is_dark { 145 } else { 64 }),
                );
                if resp.clicked() {
                    close = true;
                }
            });

        let is_high_risk = audit.trust_status == TrustStatus::HighRiskWarning;
        let is_unreviewed = audit.trust_status.requires_security_warning();
        let banner_bg = if is_high_risk {
            p.danger_surface
        } else if is_unreviewed {
            p.warning_surface
        } else {
            p.success_surface
        };
        let banner_fg = if is_high_risk {
            p.danger_fg
        } else if is_unreviewed {
            p.warning_fg
        } else {
            p.success_fg
        };

        let modal_rect = egui::Rect::from_center_size(vp.center(), Vec2::new(modal_w, modal_h));
        egui::Area::new(egui::Id::new("xyz_plugin_risk_modal"))
            .order(egui::Order::Foreground)
            .fixed_pos(modal_rect.min)
            .show(ctx, |ui| {
                ui.scope_builder(egui::UiBuilder::new().max_rect(modal_rect), |ui| {
                    Frame::NONE
                        .fill(p.canvas)
                        .corner_radius(CornerRadius::same(14))
                        .stroke(Stroke::new(
                            1.4_f32,
                            if is_high_risk {
                                p.danger
                            } else if is_unreviewed {
                                p.warning
                            } else {
                                p.border_strong
                            },
                        ))
                        .inner_margin(Margin::same(16))
                        .show(ui, |ui| {
                            let content_w = modal_w - 32.0;
                            let content_h = modal_h - 32.0;
                            ui.allocate_ui_with_layout(
                                Vec2::new(content_w, content_h),
                                egui::Layout::top_down(Align::Min),
                                |ui| {
                                    ui.set_min_size(Vec2::new(content_w, content_h));
                                    ui.set_max_width(content_w);
                                    // Header (flush right to content_w)
                                    ui.horizontal(|ui| {
                                        let title = if is_high_risk {
                                            "⛔ 高危插件安全预警（安装前确认）"
                                        } else if is_unreviewed {
                                            "⚠ 安全提醒：该插件未经官方审查"
                                        } else {
                                            "✓ 插件安全审计详情"
                                        };
                                        ui.label(RichText::new(title).color(banner_fg).strong().size(15.2));
                                        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                            if btn_ghost(ui, p, "×").clicked() {
                                                close = true;
                                            }
                                        });
                                    });
                                    ui.add_space(8.0);

                                    // Alert Banner (exact outer width == content_w!)
                                    Frame::NONE
                                        .fill(banner_bg)
                                        .corner_radius(CornerRadius::same(10))
                                        .stroke(Stroke::new(1.0_f32, banner_fg))
                                        .inner_margin(Margin::symmetric(12, 9))
                                        .show(ui, |ui| {
                                            let w = (content_w - 24.0).max(200.0);
                                            ui.set_width(w);
                                            ui.set_max_width(w);
                                            ui.add(egui::Label::new(RichText::new(&audit.summary_zh).color(banner_fg).size(11.8)).wrap());
                                        });
                                    ui.add_space(10.0);

                                    // Plugin Metadata & Permissions (exact outer width == content_w; 3 pills/row never stretches!)
                                    Frame::NONE
                                        .fill(p.card)
                                        .corner_radius(CornerRadius::same(10))
                                        .stroke(Stroke::new(1.0_f32, p.border))
                                        .inner_margin(Margin::symmetric(12, 9))
                                        .show(ui, |ui| {
                                            let card_inner_w = (content_w - 24.0).max(200.0);
                                            ui.set_width(card_inner_w);
                                            ui.set_max_width(card_inner_w);
                                            ui.horizontal_wrapped(|ui| {
                                                ui.label(RichText::new(&spec.name).color(p.fg).strong().size(13.0));
                                                pill_badge(ui, p, spec.format.compat_badge(), Tone::Neutral);
                                                pill_badge(
                                                    ui,
                                                    p,
                                                    &format!("风险评分 {}/100", audit.risk_score),
                                                    trust_tone(audit.trust_status),
                                                );
                                            });
                                            ui.add_space(4.0);
                                            ui.add(
                                                egui::Label::new(
                                                    RichText::new(format!(
                                                        "生态来源：{} · 作者：{} · 版本：{}",
                                                        spec.source_ecosystem, spec.author, spec.version
                                                    ))
                                                    .color(p.fg_muted)
                                                    .size(11.0),
                                                )
                                                .wrap(),
                                            );
                                            ui.add_space(5.0);
                                            for (row_i, chunk) in audit.requested_permissions.chunks(3).enumerate() {
                                                ui.horizontal(|ui| {
                                                    ui.spacing_mut().item_spacing.x = 5.0;
                                                    if row_i == 0 {
                                                        ui.label(RichText::new("申请权限：").color(p.fg_subtle).size(10.8));
                                                    } else {
                                                        ui.add_space(58.0);
                                                    }
                                                    for perm in chunk {
                                                        pill_badge(ui, p, perm, Tone::Neutral);
                                                    }
                                                });
                                                if row_i + 1 < audit.requested_permissions.chunks(3).len() {
                                                    ui.add_space(4.0);
                                                }
                                            }
                                        });
                                    ui.add_space(8.0);

                                    // Detailed Audit Findings (exact outer width == content_w!)
                                    ui.label(
                                        RichText::new(format!("静态安全审计明细 ({} 项)", audit.findings.len()))
                                            .color(p.fg)
                                            .strong()
                                            .size(12.0),
                                    );
                                    ui.add_space(4.0);
                                    let findings_h = (ui.available_height() - 48.0).max(110.0);
                                    egui::ScrollArea::vertical()
                                        .id_salt("xyz_plugin_risk_findings_scroll")
                                        .auto_shrink([false, false])
                                        .max_height(findings_h)
                                        .show(ui, |ui| {
                                            ui.set_width(content_w);
                                            ui.set_max_width(content_w);
                                            if audit.findings.is_empty() {
                                                ui.label(
                                                    RichText::new("✓ 未检测到危险命令、明文传输、未锁定供应链或提示词注入特征。")
                                                        .color(p.success_fg)
                                                        .size(11.5),
                                                );
                                            } else {
                                                let finding_inner_w = (content_w - 20.0).max(200.0);
                                                for f in &audit.findings {
                                                    let f_tone = match f.severity {
                                                        FindingSeverity::Critical => Tone::Danger,
                                                        FindingSeverity::Warn => Tone::Warning,
                                                        FindingSeverity::Info => Tone::Neutral,
                                                    };
                                                    Frame::NONE
                                                        .fill(p.card)
                                                        .corner_radius(CornerRadius::same(8))
                                                        .stroke(Stroke::new(1.0_f32, p.border))
                                                        .inner_margin(Margin::symmetric(10, 7))
                                                        .show(ui, |ui| {
                                                            ui.set_width(finding_inner_w);
                                                            ui.set_max_width(finding_inner_w);
                                                            ui.horizontal_wrapped(|ui| {
                                                                pill_badge(ui, p, f.severity.label_zh(), f_tone);
                                                                ui.label(RichText::new(&f.title).color(p.fg).strong().size(11.6));
                                                            });
                                                            ui.add_space(2.0);
                                                            ui.add(egui::Label::new(RichText::new(&f.detail).color(p.fg_muted).size(10.8)).wrap());
                                                            ui.add(
                                                                egui::Label::new(
                                                                    RichText::new(format!("安全建议：{}", f.mitigation))
                                                                        .color(p.fg_subtle)
                                                                        .size(10.4),
                                                                )
                                                                .wrap(),
                                                            );
                                                        });
                                                    ui.add_space(5.0);
                                                }
                                            }
                                        });

                                ui.add_space(8.0);
                                hairline_divider(ui, p);
                                ui.add_space(8.0);

                                // Bottom Action Bar: Freedom to Install with Safe Default!
                                ui.horizontal(|ui| {
                                    if btn_ghost(ui, p, "取消").clicked() {
                                        close = true;
                                    }
                                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                        if btn_accent(ui, p, "以严格沙盒安装（推荐）")
                                            .on_hover_text("禁用自动 Hook · 延迟 Manifest 加载 · 敏感操作强制 L2 拍板")
                                            .clicked()
                                        {
                                            match self.orch.install_marketplace_plugin(
                                                spec.clone(),
                                                &raw_src,
                                                PluginSandboxLevel::StrictSandbox,
                                                true,
                                            ) {
                                                Ok(rec) => {
                                                    self.plugin_custom_input.clear();
                                                    self.set_toast(format!(
                                                        "已以「严格沙盒」安装「{}」（风险已记录）",
                                                        rec.spec.name
                                                    ));
                                                    close = true;
                                                }
                                                Err(e) => self.set_toast(e.to_string()),
                                            }
                                        }
                                        let free_lbl = if is_unreviewed {
                                            "已知晓风险，自由安装"
                                        } else {
                                            "标准模式安装"
                                        };
                                        if btn_secondary(ui, p, free_lbl).clicked() {
                                            match self.orch.install_marketplace_plugin(
                                                spec.clone(),
                                                &raw_src,
                                                PluginSandboxLevel::Standard,
                                                true,
                                            ) {
                                                Ok(rec) => {
                                                    self.plugin_custom_input.clear();
                                                    self.set_toast(format!(
                                                        "已自由安装「{}」（{}）",
                                                        rec.spec.name,
                                                        rec.sandbox.label_zh()
                                                    ));
                                                    close = true;
                                                }
                                                Err(e) => self.set_toast(e.to_string()),
                                            }
                                        }
                                    });
                                });
                            });
                        });
                });
            });

        if close {
            if !self.plugin_pending_queue.is_empty() {
                self.plugin_pending_risk = Some(self.plugin_pending_queue.remove(0));
            } else {
                self.plugin_pending_risk = None;
            }
        }
    }
}
