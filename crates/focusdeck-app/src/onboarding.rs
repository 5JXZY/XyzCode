//! Serene Apple/Linear-Grade First-Run Setup Sheet (Language · Color Palette · Focus Scene)
//! + Anytime Quick Language & Theme Switcher Popover.

use crate::i18n::{tr, UiLanguage};
use crate::modals::modal_sheet_frame;
use crate::state::FocusDeckApp;
use crate::theme::{Palette, ThemePreset};
use crate::widgets::{btn_ghost, btn_primary, btn_secondary, hairline_divider};
use eframe::egui::{self, Align, Color32, CornerRadius, Frame, Margin, RichText, Sense, Stroke, Vec2};

impl FocusDeckApp {
    /// First-launch serene setup card: choose Language, Color Palette (live preview!), and Starting Focus in 3 seconds.
    pub(crate) fn render_first_run_setup_modal(&mut self, ctx: &egui::Context, p: &Palette) {
        let lang = self.ui_lang;
        let screen = ctx.screen_rect();
        egui::Area::new(egui::Id::new("xyz_first_run_scrim"))
            .fixed_pos(screen.min)
            .order(egui::Order::Middle)
            .show(ctx, |ui| {
                let (rect, _) = ui.allocate_exact_size(screen.size(), Sense::click());
                let scrim = if p.is_dark {
                    Color32::from_rgba_unmultiplied(0, 0, 0, 148)
                } else {
                    Color32::from_rgba_unmultiplied(15, 23, 42, 68)
                };
                ui.painter().rect_filled(rect, CornerRadius::ZERO, scrim);
            });

        egui::Window::new("xyz_first_run_setup_window")
            .order(egui::Order::Foreground)
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .fixed_size(Vec2::new(560.0, 0.0))
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .frame(modal_sheet_frame(p))
            .show(ctx, |ui| {
                ui.set_width(528.0);
                // Header: Hatching Egg Brand Mark + Live Localized Welcome Title
                ui.horizontal(|ui| {
                    let logo = if p.is_dark {
                        self.logo_dark_tex.as_ref().or(self.logo_light_tex.as_ref())
                    } else {
                        self.logo_light_tex.as_ref().or(self.logo_dark_tex.as_ref())
                    };
                    if let Some(tex) = logo {
                        ui.add(
                            egui::Image::new(tex)
                                .fit_to_exact_size(Vec2::splat(36.0))
                                .corner_radius(CornerRadius::same(10)),
                        );
                        ui.add_space(6.0);
                    }
                    ui.vertical(|ui| {
                        ui.label(RichText::new(tr(lang, "setup.title")).color(p.fg).strong().size(18.0));
                        ui.label(RichText::new(tr(lang, "setup.sub")).color(p.fg_muted).size(11.4));
                    });
                });

                ui.add_space(12.0);
                hairline_divider(ui, p);
                ui.add_space(12.0);

                // 1. Language Picker (5 Native Languages — switches UI live on click!)
                ui.label(RichText::new(tr(lang, "setup.sec_lang")).color(p.fg).strong().size(12.4));
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                    for l in UiLanguage::all() {
                        let sel = *l == self.ui_lang;
                        let resp = if sel {
                            btn_primary(ui, p, l.native_name())
                        } else {
                            btn_secondary(ui, p, l.native_name())
                        };
                        if resp.clicked() {
                            self.set_ui_language(*l);
                        }
                    }
                });

                ui.add_space(14.0);

                // 2. Color Palette Picker (5 Curated Swatches — repaints whole app live on click!)
                ui.label(RichText::new(tr(lang, "setup.sec_theme")).color(p.fg).strong().size(12.4));
                ui.add_space(6.0);
                ui.columns(5, |cols| {
                    for (idx, preset) in ThemePreset::all().iter().enumerate() {
                        let sel = *preset == self.theme_preset;
                        let (bg_sw, acc_sw) = preset.swatch();
                        let card = Frame::NONE
                            .fill(if sel { p.accent_surface } else { p.card_elevated })
                            .corner_radius(CornerRadius::same(10))
                            .stroke(Stroke::new(
                                if sel { 1.6_f32 } else { 1.0_f32 },
                                if sel { p.accent } else { p.border },
                            ))
                            .inner_margin(Margin::symmetric(6, 8))
                            .show(&mut cols[idx], |ui| {
                                ui.vertical_centered(|ui| {
                                    // Mini dual-tone swatch pill
                                    let (sr, _) = ui.allocate_exact_size(Vec2::new(42.0, 22.0), Sense::hover());
                                    ui.painter().rect_filled(sr, CornerRadius::same(6), bg_sw);
                                    ui.painter().rect_stroke(
                                        sr,
                                        CornerRadius::same(6),
                                        Stroke::new(1.0_f32, p.border_strong),
                                        egui::StrokeKind::Inside,
                                    );
                                    ui.painter().circle_filled(
                                        egui::pos2(sr.right() - 9.0, sr.center().y),
                                        5.5,
                                        acc_sw,
                                    );
                                    ui.add_space(5.0);
                                    ui.label(
                                        RichText::new(preset.name(lang))
                                            .color(if sel { p.accent_fg } else { p.fg })
                                            .strong()
                                            .size(10.6),
                                    );
                                });
                            });
                        let r = card
                            .response
                            .interact(Sense::click())
                            .on_hover_cursor(egui::CursorIcon::PointingHand);
                        if r.clicked() {
                            self.apply_theme_preset(ctx, *preset);
                        }
                    }
                });

                ui.add_space(14.0);

                // 3. Optional Quick Focus Scene (4 flagship scenarios + 27-profession launchpad shortcut)
                ui.label(RichText::new(tr(lang, "setup.sec_scene")).color(p.fg).strong().size(12.4));
                ui.add_space(6.0);
                let cur_prof_id = self.orch.profession_id();
                let scenes: &[(&str, &str, &str)] = match lang {
                    UiLanguage::En => &[
                        ("fullstack", "Engineering", "Code, Git Worktree & Diff"),
                        ("ai_video", "AI Video", "Storyboard, DNA Lock & .srt"),
                        ("product", "Product / Write", "Specs, PRDs & Briefings"),
                        ("legal", "Legal / Review", "Redline Contract & Risk"),
                    ],
                    UiLanguage::Ja => &[
                        ("fullstack", "開発・エンジニア", "コード・Worktree・差分"),
                        ("ai_video", "AI 動画制作", "絵コンテ・DNA固定・字幕"),
                        ("product", "企画・ライティング", "仕様書・レポート作成"),
                        ("legal", "法務・契約レビュー", "条項比較・リスク検査"),
                    ],
                    UiLanguage::Ko => &[
                        ("fullstack", "소프트웨어 개발", "코드 · Worktree · Diff"),
                        ("ai_video", "AI 영상 제작", "스토리보드 · DNA 고정"),
                        ("product", "기획 / 문서", "스펙 · 리포트 작성"),
                        ("legal", "법무 / 검토", "계약서 비교 · 리스크"),
                    ],
                    _ => &[
                        ("fullstack", "全栈 / 软件研发", "写代码 · 隔离分支 · 审阅"),
                        ("ai_video", "AI 视频制作", "分镜 · DNA 锁脸 · 字幕"),
                        ("product", "产品 / 写作汇报", "PRD · 方案 · 纯净汇报稿"),
                        ("legal", "法务 / 合同审阅", "红蓝修订 · 条款风险排查"),
                    ],
                };
                ui.columns(4, |cols| {
                    for (idx, (pid, title, sub)) in scenes.iter().enumerate() {
                        let sel = cur_prof_id == *pid;
                        let card = Frame::NONE
                            .fill(if sel { p.accent_surface } else { p.card_elevated })
                            .corner_radius(CornerRadius::same(10))
                            .stroke(Stroke::new(
                                if sel { 1.4_f32 } else { 1.0_f32 },
                                if sel { p.accent } else { p.border },
                            ))
                            .inner_margin(Margin::symmetric(8, 7))
                            .show(&mut cols[idx], |ui| {
                                ui.set_width(ui.available_width());
                                ui.set_min_height(38.0);
                                ui.label(
                                    RichText::new(*title)
                                        .color(if sel { p.accent_fg } else { p.fg })
                                        .strong()
                                        .size(11.4),
                                );
                                ui.label(RichText::new(*sub).color(p.fg_subtle).size(9.8));
                            });
                        let r = card
                            .response
                            .interact(Sense::click())
                            .on_hover_cursor(egui::CursorIcon::PointingHand);
                        if r.clicked() {
                            if let Ok(prof) = self.orch.switch_profession_with_mind_graph(pid) {
                                self.apply_profession_ui_sync(prof.canvas_kind, false);
                            }
                        }
                    }
                });

                ui.add_space(16.0);
                hairline_divider(ui, p);
                ui.add_space(10.0);

                ui.horizontal(|ui| {
                    ui.label(RichText::new(tr(lang, "setup.footer_tip")).color(p.fg_subtle).size(10.6));
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        if btn_primary(ui, p, tr(lang, "setup.start_btn")).clicked() {
                            self.complete_first_run_setup();
                        }
                    });
                });
            });
    }

    /// Quick Language & Theme Popover triggered anytime from the bottom-left rail.
    pub(crate) fn render_appearance_popover(&mut self, ctx: &egui::Context, p: &Palette) {
        let lang = self.ui_lang;
        egui::Window::new("xyz_appearance_popover")
            .order(egui::Order::Foreground)
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .fixed_size(Vec2::new(320.0, 0.0))
            .anchor(egui::Align2::LEFT_BOTTOM, Vec2::new(56.0, -18.0))
            .frame(modal_sheet_frame(p))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(tr(lang, "setup.sec_lang")).color(p.fg).strong().size(12.2));
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        if btn_ghost(ui, p, "×").clicked() {
                            self.show_appearance_popover = false;
                        }
                    });
                });
                ui.add_space(5.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(5.0, 5.0);
                    for l in UiLanguage::all() {
                        let sel = *l == self.ui_lang;
                        let r = if sel { btn_primary(ui, p, l.native_name()) } else { btn_secondary(ui, p, l.native_name()) };
                        if r.clicked() {
                            self.set_ui_language(*l);
                        }
                    }
                });
                ui.add_space(10.0);
                hairline_divider(ui, p);
                ui.add_space(8.0);
                ui.label(RichText::new(tr(lang, "setup.sec_theme")).color(p.fg).strong().size(12.2));
                ui.add_space(5.0);
                for preset in ThemePreset::all() {
                    let sel = *preset == self.theme_preset;
                    let (bg_sw, acc_sw) = preset.swatch();
                    let row = Frame::NONE
                        .fill(if sel { p.accent_surface } else { Color32::TRANSPARENT })
                        .corner_radius(CornerRadius::same(8))
                        .stroke(Stroke::new(1.0_f32, if sel { p.accent_border } else { Color32::TRANSPARENT }))
                        .inner_margin(Margin::symmetric(8, 5))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                let (sr, _) = ui.allocate_exact_size(Vec2::new(26.0, 14.0), Sense::hover());
                                ui.painter().rect_filled(sr, CornerRadius::same(4), bg_sw);
                                ui.painter().rect_stroke(sr, CornerRadius::same(4), Stroke::new(1.0_f32, p.border_strong), egui::StrokeKind::Inside);
                                ui.painter().circle_filled(egui::pos2(sr.right() - 6.0, sr.center().y), 3.8, acc_sw);
                                ui.label(RichText::new(preset.name(lang)).color(if sel { p.accent_fg } else { p.fg }).strong().size(11.6));
                                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                    if sel {
                                        ui.label(RichText::new("✓").color(p.accent_fg).strong().size(11.4));
                                    }
                                });
                            });
                        });
                    if row
                        .response
                        .interact(Sense::click())
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .clicked()
                    {
                        self.apply_theme_preset(ctx, *preset);
                    }
                }
            });
    }
}
