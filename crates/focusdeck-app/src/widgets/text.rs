//! XyzCode Rich Markdown Renderer:
//! - Hardened fenced code blocks with language header bar + 1-click `复制` button + syntax highlighting
//! - GitHub Callout Alerts (`> [!NOTE]`, `[!TIP]`, `[!IMPORTANT]`, `[!WARNING]`, `[!CAUTION]`)
//! - Blockquotes (`> ...`), Horizontal Rules (`---`), Native Tables (`| A | B |`)
//! - Task Checkboxes (`- [x]` / `- [ ]`), Ordered Lists (`1.`), Headings (`#`/`##`/`###`)
//! - Inline `**bold**`, `` `code` ``, `[label](https://...)` clickable links + `file:line` extractor!

use crate::theme::Palette;
use eframe::egui::{self, Align, Color32, CornerRadius, Frame, Margin, RichText, Sense, Stroke, Vec2};

fn is_table_separator(line: &str) -> bool {
    let t = line.trim();
    if !t.contains('|') {
        return false;
    }
    let cells: Vec<&str> = t.trim_matches('|').split('|').collect();
    !cells.is_empty()
        && cells.iter().all(|c| {
            let s = c.trim();
            !s.is_empty() && s.chars().all(|ch| matches!(ch, '-' | ':' | ' ')) && s.contains('-')
        })
}

fn split_table_cells(line: &str) -> Vec<String> {
    line.trim()
        .trim_matches('|')
        .split('|')
        .map(|s| s.trim().to_string())
        .collect()
}

fn is_horizontal_rule(trimmed: &str) -> bool {
    if trimmed.len() < 3 {
        return false;
    }
    let non_ws: String = trimmed.chars().filter(|c| !c.is_whitespace()).collect();
    non_ws.len() >= 3
        && (non_ws.chars().all(|c| c == '-')
            || non_ws.chars().all(|c| c == '*')
            || non_ws.chars().all(|c| c == '_'))
}

fn parse_ordered_prefix(trimmed: &str) -> Option<(&str, &str)> {
    let dot = trimmed.find(". ")?;
    let num = &trimmed[..dot];
    if !num.is_empty() && num.len() <= 3 && num.chars().all(|c| c.is_ascii_digit()) {
        Some((num, &trimmed[dot + 2..]))
    } else {
        None
    }
}

/// Extracts workspace `(rel_path, optional_line)` references mentioned inside an AI message
/// (supports `path/to/file.rs:42`, `path\to\file.rs:42`, `path/to/file.rs#L42`, and plain `path/to/file.rs`).
pub fn extract_file_line_refs(content: &str, known_files: &[String], max_refs: usize) -> Vec<(String, Option<usize>)> {
    let normalized = content.replace('\\', "/");
    let mut out = Vec::new();
    for f in known_files {
        if f.len() < 4 || out.len() >= max_refs {
            continue;
        }
        if let Some(pos) = normalized.find(f.as_str()) {
            let after = &normalized[pos + f.len()..];
            let line_no = if let Some(rest) = after.strip_prefix(':').or_else(|| after.strip_prefix("#L")) {
                let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
                digits.parse::<usize>().ok().filter(|&n| n > 0)
            } else {
                None
            };
            out.push((f.clone(), line_no));
        }
    }
    out
}

/// XyzCode Pure-Rust Rich Markdown renderer.
pub fn rich_markdown_block(ui: &mut egui::Ui, p: &Palette, text: &str) {
    let lines: Vec<&str> = text.lines().collect();
    let mut i = 0usize;

    while i < lines.len() {
        let raw_line = lines[i];
        let trimmed = raw_line.trim();
        if trimmed.is_empty() {
            ui.add_space(4.0);
            i += 1;
            continue;
        }

        // 1. Horizontal Rule (`---`, `***`, `___`)
        if is_horizontal_rule(trimmed) {
            ui.add_space(4.0);
            let w = ui.available_width().max(40.0);
            let (r, _) = ui.allocate_exact_size(Vec2::new(w, 1.0), Sense::hover());
            ui.painter().line_segment(
                [egui::pos2(r.left(), r.center().y), egui::pos2(r.right(), r.center().y)],
                Stroke::new(1.0_f32, p.divider),
            );
            ui.add_space(5.0);
            i += 1;
            continue;
        }

        // 2. Fenced Code Block (supports ``` / ```` / ~~~ nested fences + XyzCode Header + horizontal scroll!)
        let fence_char = if trimmed.starts_with("```") {
            Some('`')
        } else if trimmed.starts_with("~~~") {
            Some('~')
        } else {
            None
        };
        if let Some(fch) = fence_char {
            let fence_len = trimmed.chars().take_while(|&c| c == fch).count();
            let after_fence = &trimmed[fence_len..];
            let lang = after_fence.trim().split_whitespace().next().unwrap_or("text");
            let mut code_lines = Vec::new();
            let block_idx = i;
            i += 1;
            while i < lines.len() {
                let close_t = lines[i].trim();
                let close_len = close_t.chars().take_while(|&c| c == fch).count();
                if close_len >= fence_len && close_t[close_len..].trim().is_empty() {
                    i += 1;
                    break;
                }
                code_lines.push(lines[i]);
                i += 1;
            }
            let full_code = code_lines.join("\n");
            let fake_path = format!("snippet.{}", if lang.is_empty() { "txt" } else { lang });
            Frame::NONE
                .fill(p.card)
                .corner_radius(CornerRadius::same(10))
                .stroke(Stroke::new(1.0_f32, p.border))
                .inner_margin(Margin::ZERO)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    // Two-tone XyzCode header band: Language pill + 1-click Copy Code button
                    Frame::NONE
                        .fill(p.tab_strip)
                        .corner_radius(CornerRadius { nw: 10, ne: 10, sw: 0, se: 0 })
                        .inner_margin(Margin::symmetric(10, 5))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(lang.to_ascii_uppercase())
                                        .monospace()
                                        .color(p.fg_muted)
                                        .strong()
                                        .size(9.8),
                                );
                                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                    let now = ui.ctx().input(|i| i.time);
                                    let copy_id = ui.make_persistent_id(format!("md_copy_ok_{}", block_idx));
                                    let copied_until = ui.ctx().data(|d| d.get_temp::<f64>(copy_id)).unwrap_or(0.0);
                                    let just_copied = now < copied_until;
                                    if just_copied {
                                        ui.ctx().request_repaint_after(std::time::Duration::from_millis(250));
                                    }
                                    let btn_lbl = if just_copied { "✓ 已复制" } else { "复制代码" };
                                    if ui
                                        .add(
                                            egui::Button::new(
                                                RichText::new(btn_lbl)
                                                    .color(if just_copied { p.success_fg } else { p.fg_muted })
                                                    .size(10.0),
                                            )
                                            .fill(if just_copied { p.success_surface } else { p.card })
                                            .stroke(Stroke::new(1.0_f32, if just_copied { p.success } else { p.border }))
                                            .corner_radius(CornerRadius::same(5)),
                                        )
                                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                                        .on_hover_text("一键复制整段代码到剪贴板")
                                        .clicked()
                                    {
                                        ui.ctx().copy_text(full_code.clone());
                                        ui.ctx().data_mut(|d| d.insert_temp(copy_id, now + 1.8));
                                    }
                                });
                            });
                        });
                    let div_w = ui.available_width().max(20.0);
                    let (dr, _) = ui.allocate_exact_size(Vec2::new(div_w, 1.0), Sense::hover());
                    ui.painter().line_segment(
                        [egui::pos2(dr.left(), dr.center().y), egui::pos2(dr.right(), dr.center().y)],
                        Stroke::new(1.0_f32, p.divider),
                    );
                    Frame::NONE
                        .fill(if p.is_dark { p.canvas } else { p.card })
                        .corner_radius(CornerRadius { nw: 0, ne: 0, sw: 10, se: 10 })
                        .inner_margin(Margin::symmetric(10, 7))
                        .show(ui, |ui| {
                            egui::ScrollArea::horizontal()
                                .id_salt(format!("md_code_h_{}", block_idx))
                                .show(ui, |ui| {
                                    ui.spacing_mut().item_spacing.y = 1.5;
                                    for (ln, cl) in code_lines.iter().enumerate() {
                                        ui.horizontal(|ui| {
                                            ui.spacing_mut().item_spacing.x = 10.0;
                                            if code_lines.len() >= 3 {
                                                ui.label(
                                                    RichText::new(format!("{:>2}", ln + 1))
                                                        .monospace()
                                                        .color(p.fg_subtle)
                                                        .size(10.0),
                                                );
                                            }
                                            let job = syntax_highlight_code_job(p, &fake_path, cl, p.fg);
                                            ui.add(egui::Label::new(job).wrap_mode(egui::TextWrapMode::Extend));
                                        });
                                    }
                                });
                        });
                });
            ui.add_space(6.0);
            continue;
        }

        // 3. GitHub Callout Alerts (`> [!TIP]`, `[!NOTE]`, `[!IMPORTANT]`, `[!WARNING]`, `[!CAUTION]`) & Blockquotes
        if trimmed.starts_with('>') {
            let mut quote_lines = Vec::new();
            while i < lines.len() && lines[i].trim().starts_with('>') {
                let stripped = lines[i].trim().trim_start_matches('>').trim_start();
                quote_lines.push(stripped);
                i += 1;
            }
            let first = quote_lines.first().copied().unwrap_or("");
            let alert_meta = if let Some(rest) = first.strip_prefix("[!TIP]") {
                Some(("TIP", p.success, p.success_surface, p.success_fg, rest.trim()))
            } else if let Some(rest) = first.strip_prefix("[!NOTE]") {
                Some(("NOTE", p.accent, p.accent_surface, p.accent_fg, rest.trim()))
            } else if let Some(rest) = first.strip_prefix("[!IMPORTANT]") {
                Some(("IMPORTANT", p.purple_fg, p.purple_surface, p.purple_fg, rest.trim()))
            } else if let Some(rest) = first.strip_prefix("[!WARNING]") {
                Some(("WARNING", p.warning, p.warning_surface, p.warning_fg, rest.trim()))
            } else if let Some(rest) = first.strip_prefix("[!CAUTION]") {
                Some(("CAUTION", p.danger, p.danger_surface, p.danger_fg, rest.trim()))
            } else {
                None
            };

            if let Some((tag, bar_col, bg_col, fg_col, first_rest)) = alert_meta {
                let card = Frame::NONE
                    .fill(bg_col)
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(Margin { left: 12, right: 10, top: 7, bottom: 7 })
                    .show(ui, |ui| {
                        ui.set_width((ui.available_width() - 4.0).max(80.0));
                        ui.label(RichText::new(tag).color(fg_col).strong().size(10.6));
                        if !first_rest.is_empty() {
                            render_inline_rich_line(ui, p, first_rest, fg_col);
                        }
                        for ql in quote_lines.iter().skip(1) {
                            if !ql.is_empty() {
                                render_inline_rich_line(ui, p, ql, p.fg);
                            }
                        }
                    });
                let r = card.response.rect;
                ui.painter().rect_filled(
                    egui::Rect::from_min_size(r.min, Vec2::new(3.0, r.height())),
                    CornerRadius::same(2),
                    bar_col,
                );
                ui.add_space(5.0);
                continue;
            } else {
                let card = Frame::NONE
                    .fill(Color32::TRANSPARENT)
                    .inner_margin(Margin { left: 11, right: 4, top: 2, bottom: 2 })
                    .show(ui, |ui| {
                        for ql in &quote_lines {
                            if !ql.is_empty() {
                                render_inline_rich_line(ui, p, ql, p.fg_muted);
                            }
                        }
                    });
                let r = card.response.rect;
                ui.painter().rect_filled(
                    egui::Rect::from_min_size(r.min, Vec2::new(2.5, r.height())),
                    CornerRadius::same(1),
                    p.border_strong,
                );
                ui.add_space(4.0);
                continue;
            }
        }

        // 4. Native Markdown Table (`| col1 | col2 |` followed by `|---|---|`)
        if trimmed.contains('|') && i + 1 < lines.len() && is_table_separator(lines[i + 1]) {
            let header = split_table_cells(trimmed);
            i += 2;
            let mut rows = Vec::new();
            while i < lines.len() {
                let rl = lines[i].trim();
                if rl.is_empty() || !rl.contains('|') {
                    break;
                }
                rows.push(split_table_cells(rl));
                i += 1;
            }
            let col_n = header.len().max(1);
            let mut hdr_bottom_y: Option<f32> = None;
            let tbl_card = Frame::NONE
                .fill(p.card)
                .corner_radius(CornerRadius::same(9))
                .stroke(Stroke::new(1.0_f32, p.border))
                .inner_margin(Margin::symmetric(10, 7))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    egui::ScrollArea::horizontal()
                        .id_salt(format!("md_tbl_scroll_{}_{}", i, col_n))
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            egui::Grid::new(ui.make_persistent_id(format!("md_tbl_{}_{}", i, col_n)))
                                .num_columns(col_n)
                                .striped(true)
                                .spacing([16.0, 6.0])
                                .show(ui, |ui| {
                                    for h in &header {
                                        let r = ui.add(
                                            egui::Label::new(
                                                RichText::new(h).color(p.fg).strong().size(11.4),
                                            )
                                            .extend(),
                                        );
                                        hdr_bottom_y = Some(match hdr_bottom_y {
                                            Some(prev) => prev.max(r.rect.bottom()),
                                            None => r.rect.bottom(),
                                        });
                                    }
                                    ui.end_row();
                                    for row in &rows {
                                        for c_idx in 0..col_n {
                                            let cell = row.get(c_idx).map(String::as_str).unwrap_or("");
                                            ui.add(
                                                egui::Label::new(build_inline_job_sized(
                                                    p,
                                                    cell,
                                                    p.fg_muted,
                                                    11.4,
                                                ))
                                                .extend(),
                                            );
                                        }
                                        ui.end_row();
                                    }
                                });
                        });
                });
            // Subtle editorial 1px hairline directly beneath the actual rendered table header row
            let tr = tbl_card.response.rect;
            let hdr_y = hdr_bottom_y.map(|y| y + 3.0).unwrap_or(tr.top() + 26.0);
            if hdr_y > tr.top() + 4.0 && hdr_y < tr.bottom() - 4.0 {
                ui.painter().line_segment(
                    [egui::pos2(tr.left() + 1.0, hdr_y), egui::pos2(tr.right() - 1.0, hdr_y)],
                    Stroke::new(1.0_f32, p.divider),
                );
            }
            ui.add_space(5.0);
            continue;
        }

        // 5. Markdown Headings (`#` / `##` / `###`)
        if let Some(h3) = trimmed.strip_prefix("### ") {
            ui.add_space(3.0);
            ui.label(RichText::new(h3).color(p.fg).strong().size(13.6));
            ui.add_space(2.0);
            i += 1;
            continue;
        }
        if let Some(h2) = trimmed.strip_prefix("## ") {
            ui.add_space(4.0);
            ui.label(RichText::new(h2).color(p.fg).strong().size(14.4));
            ui.add_space(2.0);
            i += 1;
            continue;
        }
        if let Some(h1) = trimmed.strip_prefix("# ") {
            ui.add_space(5.0);
            ui.label(RichText::new(h1).color(p.fg).strong().size(15.4));
            ui.add_space(3.0);
            i += 1;
            continue;
        }

        // 6. Task List Checkboxes (`- [x] ` / `- [ ] `)
        if let Some(rest) = trimmed.strip_prefix("- [x] ").or_else(|| trimmed.strip_prefix("- [X] ")) {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                ui.add_space(4.0);
                ui.label(RichText::new("✓").color(p.success_fg).strong().size(12.5));
                render_inline_rich_line(ui, p, rest, p.fg);
            });
            ui.add_space(2.0);
            i += 1;
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("- [ ] ") {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                ui.add_space(4.0);
                ui.label(RichText::new("○").color(p.fg_subtle).size(12.5));
                render_inline_rich_line(ui, p, rest, p.fg);
            });
            ui.add_space(2.0);
            i += 1;
            continue;
        }

        // 7. Ordered Lists (`1. `, `2. `)
        if let Some((num, rest)) = parse_ordered_prefix(trimmed) {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                ui.add_space(4.0);
                ui.label(RichText::new(format!("{}.", num)).color(p.fg_muted).strong().size(12.4));
                render_inline_rich_line(ui, p, rest, p.fg);
            });
            ui.add_space(2.0);
            i += 1;
            continue;
        }

        // 8. Bullets & Inline Rich Text
        let (is_bullet, content) = if let Some(rest) = trimmed.strip_prefix("• ") {
            (true, rest)
        } else if let Some(rest) = trimmed.strip_prefix("- ") {
            (true, rest)
        } else if let Some(rest) = trimmed.strip_prefix("* ") {
            (true, rest)
        } else {
            (false, trimmed)
        };

        if is_bullet {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 7.0;
                ui.add_space(4.0);
                ui.label(RichText::new("•").color(p.fg_muted).size(13.5));
                render_inline_rich_line(ui, p, content, p.fg);
            });
            ui.add_space(2.0);
        } else {
            render_inline_rich_line(ui, p, content, p.fg);
        }
        i += 1;
    }
}

fn render_inline_rich_line(ui: &mut egui::Ui, p: &Palette, content: &str, base_col: Color32) {
    // Support clickable `[title](https://...)` markdown hyperlinks cleanly
    if content.contains("](http") {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            let mut rest = content;
            while let Some(open_b) = rest.find('[') {
                if let Some(mid) = rest[open_b..].find("](") {
                    let mid_abs = open_b + mid;
                    if let Some(close_p) = rest[mid_abs + 2..].find(')') {
                        let close_abs = mid_abs + 2 + close_p;
                        let url = &rest[mid_abs + 2..close_abs];
                        if url.starts_with("http://") || url.starts_with("https://") {
                            let before = &rest[..open_b];
                            if !before.is_empty() {
                                ui.add(egui::Label::new(build_inline_job(p, before, base_col)).wrap());
                            }
                            let lbl = &rest[open_b + 1..mid_abs];
                            ui.hyperlink_to(RichText::new(lbl).color(p.accent_fg).size(13.0), url);
                            rest = &rest[close_abs + 1..];
                            continue;
                        }
                    }
                }
                break;
            }
            if !rest.is_empty() {
                ui.add(egui::Label::new(build_inline_job(p, rest, base_col)).wrap());
            }
        });
        return;
    }

    ui.add(egui::Label::new(build_inline_job(p, content, base_col)).wrap());
}

fn build_inline_job(p: &Palette, content: &str, base_col: Color32) -> egui::text::LayoutJob {
    build_inline_job_sized(p, content, base_col, 13.0)
}

fn build_inline_job_sized(
    p: &Palette,
    content: &str,
    base_col: Color32,
    size: f32,
) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob::default();
    let mut rest = content;
    while !rest.is_empty() {
        let next_bold = rest.find("**");
        let next_code = rest.find('`');
        let next_strike = rest.find("~~");
        let min_pos = [next_bold, next_code, next_strike].into_iter().flatten().min();
        if let Some(pos) = min_pos {
            if Some(pos) == next_bold {
                if pos > 0 {
                    append_plain_sized(&mut job, &rest[..pos], base_col, size);
                }
                let after = &rest[pos + 2..];
                if let Some(end) = after.find("**") {
                    job.append(
                        &after[..end],
                        0.0,
                        egui::TextFormat {
                            font_id: egui::FontId::proportional(size + 0.2),
                            color: p.fg,
                            ..Default::default()
                        },
                    );
                    rest = &after[end + 2..];
                } else {
                    append_plain_sized(&mut job, &rest[pos..], base_col, size);
                    break;
                }
            } else if Some(pos) == next_code {
                if pos > 0 {
                    append_plain_sized(&mut job, &rest[..pos], base_col, size);
                }
                let after = &rest[pos + 1..];
                if let Some(end) = after.find('`') {
                    // Use non-breaking spaces (\u{00A0}) so inline code pills NEVER split into orphan blank gray boxes on line wrap!
                    let code_inner = after[..end].replace(' ', "\u{00A0}");
                    job.append(
                        &format!("\u{00A0}{}\u{00A0}", code_inner),
                        0.0,
                        egui::TextFormat {
                            font_id: egui::FontId::monospace((size - 1.2).max(10.0)),
                            color: p.fg,
                            background: p.card_elevated,
                            ..Default::default()
                        },
                    );
                    rest = &after[end + 1..];
                } else {
                    append_plain_sized(&mut job, &rest[pos..], base_col, size);
                    break;
                }
            } else {
                if pos > 0 {
                    append_plain_sized(&mut job, &rest[..pos], base_col, size);
                }
                let after = &rest[pos + 2..];
                if let Some(end) = after.find("~~") {
                    job.append(
                        &after[..end],
                        0.0,
                        egui::TextFormat {
                            font_id: egui::FontId::proportional(size),
                            color: p.fg_subtle,
                            strikethrough: Stroke::new(1.0_f32, p.fg_subtle),
                            ..Default::default()
                        },
                    );
                    rest = &after[end + 2..];
                } else {
                    append_plain_sized(&mut job, &rest[pos..], base_col, size);
                    break;
                }
            }
        } else {
            append_plain_sized(&mut job, rest, base_col, size);
            break;
        }
    }
    job
}

fn append_plain_sized(job: &mut egui::text::LayoutJob, s: &str, color: Color32, size: f32) {
    job.append(
        s,
        0.0,
        egui::TextFormat {
            font_id: egui::FontId::proportional(size),
            color,
            ..Default::default()
        },
    );
}


pub fn truncate_chars(s: &str, max_chars: usize) -> String {
    if max_chars < 4 || s.chars().count() <= max_chars {
        return s.to_string();
    }
    let mut out: String = s.chars().take(max_chars.saturating_sub(1)).collect();
    out.push('…');
    out
}

/// Paints a smooth 60fps XyzCode open spinning progress arc (driven by `time_secs`).

/// Extension-aware 100% Pure-Rust syntax highlighter for XyzCode Diff Viewer (Rust / TS / JS / Python / TOML / JSON / Markdown).
pub fn syntax_highlight_code_job(
    p: &Palette,
    file_path: &str,
    code: &str,
    fallback_color: Color32,
) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob::default();
    let font = egui::FontId::monospace(11.2);

    let ext = file_path.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    let hash_is_comment = matches!(ext.as_str(), "py" | "toml" | "sh" | "bash" | "yml" | "yaml" | "env");
    let is_markdown = matches!(ext.as_str(), "md" | "markdown");

    let (kw_col, str_col, num_col, type_col, cmt_col) = if p.is_dark {
        (
            Color32::from_rgb(238, 146, 94),  // warm terracotta keywords
            Color32::from_rgb(245, 206, 124), // sunlit honey strings
            Color32::from_rgb(226, 152, 186), // warm rose-plum literals
            Color32::from_rgb(154, 212, 168), // botanical sage types / headings
            p.fg_subtle,
        )
    } else {
        (
            Color32::from_rgb(186, 78, 32),   // burnt sienna keywords
            Color32::from_rgb(158, 102, 18),  // warm ochre strings
            Color32::from_rgb(148, 54, 96),   // warm plum literals
            Color32::from_rgb(42, 114, 68),   // botanical forest types / headings
            p.fg_subtle,
        )
    };

    let push = |job: &mut egui::text::LayoutJob, s: &str, color: Color32| {
        if !s.is_empty() {
            job.append(
                s,
                0.0,
                egui::TextFormat {
                    font_id: font.clone(),
                    color,
                    ..Default::default()
                },
            );
        }
    };

    // Markdown headings stay bright accent blue instead of grey comments!
    if is_markdown && code.trim_start().starts_with('#') {
        push(&mut job, code, type_col);
        return job;
    }

    let bytes = code.as_bytes();
    let len = bytes.len();
    let mut i = 0;

    while i < len {
        // Rust attribute `#[...]` / `#![...]`
        if !hash_is_comment && !is_markdown && bytes[i] == b'#' && i + 1 < len && (bytes[i + 1] == b'[' || bytes[i + 1] == b'!') {
            push(&mut job, &code[i..], kw_col);
            break;
        }
        // Line comment: // or (language-appropriate) #
        if (bytes[i] == b'/' && i + 1 < len && bytes[i + 1] == b'/')
            || (hash_is_comment && bytes[i] == b'#' && (i == 0 || bytes[i - 1].is_ascii_whitespace()))
        {
            push(&mut job, &code[i..], cmt_col);
            break;
        }
        // Quoted string or Markdown backtick code span (UTF-8 char-boundary safe even for `"C:\中文"`!)
        if bytes[i] == b'"' || bytes[i] == b'\'' || (is_markdown && bytes[i] == b'`') {
            let q = bytes[i];
            let start = i;
            i += 1;
            while i < len {
                let Some(ch) = code[i..].chars().next() else {
                    break;
                };
                let step = ch.len_utf8();
                if ch == '\\' && i + 1 < len {
                    i += 1;
                    if let Some(esc_ch) = code[i..].chars().next() {
                        i += esc_ch.len_utf8();
                    }
                    continue;
                }
                i += step;
                if step == 1 && bytes[i - 1] == q {
                    break;
                }
            }
            push(&mut job, &code[start..i], str_col);
            continue;
        }
        // Numeric literal
        if bytes[i].is_ascii_digit() && (i == 0 || !bytes[i - 1].is_ascii_alphanumeric() && bytes[i - 1] != b'_') {
            let start = i;
            while i < len && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'.' || bytes[i] == b'_') {
                i += 1;
            }
            push(&mut job, &code[start..i], num_col);
            continue;
        }
        // Identifier / Keyword / PascalCase Type
        if bytes[i].is_ascii_alphabetic() || bytes[i] == b'_' {
            let start = i;
            while i < len && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            let word = &code[start..i];
            let col = if matches!(
                word,
                "pub" | "fn" | "let" | "mut" | "struct" | "enum" | "impl" | "trait" | "use" | "mod"
                    | "match" | "if" | "else" | "for" | "while" | "loop" | "return" | "async"
                    | "await" | "const" | "static" | "type" | "where" | "ref" | "self" | "Self"
                    | "true" | "false" | "export" | "import" | "from" | "function" | "class"
                    | "interface" | "def" | "None" | "Some" | "Ok" | "Err"
            ) {
                kw_col
            } else if word.as_bytes()[0].is_ascii_uppercase() && word.len() > 1 {
                type_col
            } else {
                fallback_color
            };
            push(&mut job, word, col);
            continue;
        }
        let Some(ch) = code[i..].chars().next() else {
            break;
        };
        let next = i + ch.len_utf8();
        push(&mut job, &code[i..next], fallback_color);
        i = next;
    }

    job
}

/// Smart UTF-8 middle truncation preserving both head and tail (`src/core/…/vault.rs`).
pub fn middle_ellipsis(s: &str, max_chars: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= max_chars || max_chars < 5 {
        return s.to_string();
    }
    let keep_head = (max_chars - 1) / 2;
    let keep_tail = max_chars - 1 - keep_head;
    let head: String = chars[..keep_head].iter().collect();
    let tail: String = chars[chars.len() - keep_tail..].iter().collect();
    format!("{}…{}", head, tail)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_syntax_highlighter_utf8_backslash_and_unclosed_strings_never_panic() {
        let p = Palette::from_dark(false);
        let tricky_cases = [
            r#"let win_path = "C:\中文目录\文件.rs";"#,
            r#"let unclosed = "D:\项目\未闭合"#,
            r#"let escaped_cn = "a\中\文b";"#,
            r#"let raw = '单引号\汉';"#,
            "pub fn 测试函数(参数: &str) -> Result<usize, String> { Ok(参数.len()) }",
        ];
        for line in tricky_cases {
            let job = syntax_highlight_code_job(&p, "sample.rs", line, p.fg);
            assert_eq!(job.text, line);
        }
    }
}
