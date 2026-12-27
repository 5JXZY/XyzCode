//! Rich Markdown rendering (hardened code fences, native tables, headings), UTF-8 safe truncation
//! & extension-aware Pure-Rust Diff syntax highlighting.

use crate::theme::Palette;
use eframe::egui::{self, Color32, CornerRadius, Frame, Margin, RichText, Stroke};

fn is_table_separator(line: &str) -> bool {
    let t = line.trim();
    if !t.contains('|') {
        return false;
    }
    let cells: Vec<&str> = t.trim_matches('|').split('|').collect();
    !cells.is_empty()
        && cells
            .iter()
            .all(|c| {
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

/// Hardened Pure-Rust Markdown renderer:
/// - Orca `#86897` & `#86875` defense: trims trailing tabs/spaces on closing fences & auto-closes truncated fences!
/// - Native Markdown Tables (`| A | B |` + `|---|---|`)
/// - Headings (`#` / `##` / `###`), bullets, inline `**bold**` & `` `code` ``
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

        // 1. Fenced code block (handles trailing tabs/whitespace on closing ``` AND unclosed truncated fences!)
        if let Some(after_fence) = trimmed.strip_prefix("```") {
            let lang = after_fence.trim().split_whitespace().next().unwrap_or("txt");
            let mut code_lines = Vec::new();
            i += 1;
            while i < lines.len() {
                let close_check = lines[i].trim_end_matches(|c: char| c.is_whitespace());
                if close_check.trim_start().starts_with("```") && close_check.trim() == "```" {
                    i += 1;
                    break;
                }
                code_lines.push(lines[i]);
                i += 1;
            }
            let fake_path = format!("snippet.{}", if lang.is_empty() { "txt" } else { lang });
            Frame::NONE
                .fill(p.card_elevated)
                .corner_radius(CornerRadius::same(8))
                .stroke(Stroke::new(1.0_f32, p.border))
                .inner_margin(Margin::symmetric(10, 7))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    if !lang.is_empty() && lang != "txt" {
                        ui.label(RichText::new(lang).monospace().color(p.fg_subtle).size(10.0));
                        ui.add_space(2.0);
                    }
                    for cl in code_lines {
                        let job = syntax_highlight_code_job(p, &fake_path, cl, p.fg);
                        ui.add(egui::Label::new(job).wrap());
                    }
                });
            ui.add_space(5.0);
            continue;
        }

        // 2. Native Markdown Table (`| col1 | col2 |` followed by `|---|---|`)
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
            Frame::NONE
                .fill(p.card)
                .corner_radius(CornerRadius::same(8))
                .stroke(Stroke::new(1.0_f32, p.border))
                .inner_margin(Margin::symmetric(8, 6))
                .show(ui, |ui| {
                    egui::Grid::new(ui.make_persistent_id(format!("md_tbl_{}_{}", i, col_n)))
                        .num_columns(col_n)
                        .striped(true)
                        .spacing([12.0, 5.0])
                        .show(ui, |ui| {
                            for h in &header {
                                ui.label(RichText::new(h).color(p.fg).strong().size(11.6));
                            }
                            ui.end_row();
                            for row in &rows {
                                for c_idx in 0..col_n {
                                    let cell = row.get(c_idx).map(String::as_str).unwrap_or("");
                                    ui.label(RichText::new(cell).color(p.fg_muted).size(11.4));
                                }
                                ui.end_row();
                            }
                        });
                });
            ui.add_space(5.0);
            continue;
        }

        // 3. Markdown Headings (`#` / `##` / `###`)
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

        // 4. Bullets & Inline Rich Text
        let (is_bullet, content) = if let Some(rest) = trimmed.strip_prefix("• ") {
            (true, rest)
        } else if let Some(rest) = trimmed.strip_prefix("- ") {
            (true, rest)
        } else if let Some(rest) = trimmed.strip_prefix("* ") {
            (true, rest)
        } else {
            (false, trimmed)
        };

        let mut job = egui::text::LayoutJob::default();
        let mut rest = content;
        while !rest.is_empty() {
            let next_bold = rest.find("**");
            let next_code = rest.find('`');
            match (next_bold, next_code) {
                (Some(b), c) if c.map(|ci| b < ci).unwrap_or(true) => {
                    if b > 0 {
                        append_plain(&mut job, &rest[..b], p.fg);
                    }
                    let after = &rest[b + 2..];
                    if let Some(end) = after.find("**") {
                        job.append(
                            &after[..end],
                            0.0,
                            egui::TextFormat {
                                font_id: egui::FontId::proportional(13.2),
                                color: p.fg,
                                ..Default::default()
                            },
                        );
                        rest = &after[end + 2..];
                    } else {
                        append_plain(&mut job, &rest[b..], p.fg);
                        break;
                    }
                }
                (_, Some(c)) => {
                    if c > 0 {
                        append_plain(&mut job, &rest[..c], p.fg);
                    }
                    let after = &rest[c + 1..];
                    if let Some(end) = after.find('`') {
                        job.append(
                            &format!(" {} ", &after[..end]),
                            0.0,
                            egui::TextFormat {
                                font_id: egui::FontId::monospace(11.8),
                                color: p.fg,
                                background: p.card_elevated,
                                ..Default::default()
                            },
                        );
                        rest = &after[end + 1..];
                    } else {
                        append_plain(&mut job, &rest[c..], p.fg);
                        break;
                    }
                }
                _ => {
                    append_plain(&mut job, rest, p.fg);
                    break;
                }
            }
        }

        if is_bullet {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 7.0;
                ui.add_space(4.0);
                ui.label(RichText::new("•").color(p.fg_muted).size(13.5));
                ui.add(egui::Label::new(job).wrap());
            });
            ui.add_space(2.0);
        } else {
            ui.add(egui::Label::new(job).wrap());
        }
        i += 1;
    }
}

fn append_plain(job: &mut egui::text::LayoutJob, s: &str, color: Color32) {
    job.append(
        s,
        0.0,
        egui::TextFormat {
            font_id: egui::FontId::proportional(13.2),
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

/// Paints a smooth 60fps Orca-style open spinning progress arc (driven by `time_secs`).

/// Extension-aware 100% Pure-Rust syntax highlighter for Orca Diff Viewer (Rust / TS / JS / Python / TOML / JSON / Markdown).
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
        // Quoted string or Markdown backtick code span
        if bytes[i] == b'"' || bytes[i] == b'\'' || (is_markdown && bytes[i] == b'`') {
            let q = bytes[i];
            let start = i;
            i += 1;
            while i < len {
                if bytes[i] == b'\\' && i + 1 < len {
                    i += 2;
                    continue;
                }
                if bytes[i] == q {
                    i += 1;
                    break;
                }
                i += 1;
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
        let ch = code[i..].chars().next().unwrap();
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
