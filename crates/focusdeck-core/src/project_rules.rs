//! P0-2: Zero-Migration Project-Native Rules Engine.
//!
//! Auto-discovers and compiles repository rules from:
//! - `AGENTS.md`, `CLAUDE.md`, `.cursorrules`, `.windsurfrules`, `.clinerules`
//! - `.cursor/rules/*.mdc` & `.cursor/rules/*.md` (YAML frontmatter `globs:` & `alwaysApply:`)
//! - `.xyzcode/rules/*.md` (XyzCode native glob-triggered rules)
//!
//! Features:
//! - Zero external crates (pure Rust YAML frontmatter + `**`/`*`/`?` glob matcher)
//! - Smart Glob Activation: rules with `globs` only fire when touched/dirty/mentioned files match!
//! - Token Budget Meter: enforces a configurable character/token ceiling and flags over-budget rules.

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

pub const DEFAULT_RULES_BUDGET_CHARS: usize = 12_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RuleTriggerMode {
    Always,
    Glob,
    Manual,
}

impl RuleTriggerMode {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Always => "常驻",
            Self::Glob => "按路径",
            Self::Manual => "手动",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectRule {
    pub id: String,
    pub source_format: String, // "AGENTS.md" | "CLAUDE.md" | ".cursorrules" | ".cursor/rules" | ".xyzcode/rules"
    pub rel_path: String,
    pub description: String,
    pub trigger: RuleTriggerMode,
    pub globs: Vec<String>,
    pub body: String,
    pub char_count: usize,
    pub matched_files: Vec<String>,
    pub active: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RulesEvalReport {
    pub discovered: Vec<ProjectRule>,
    pub active_count: usize,
    pub total_active_chars: usize,
    pub estimated_tokens: usize,
    pub budget_chars: usize,
    pub over_budget: bool,
    pub prompt_block: String,
}

/// Pure-Rust glob matcher supporting `*` (single segment), `**` (any depth), and `?` (single char).
pub fn glob_matches(pattern: &str, path: &str) -> bool {
    let pat = pattern.trim().replace('\\', "/").trim_start_matches("./").to_string();
    let txt = path.trim().replace('\\', "/").trim_start_matches("./").to_string();
    if pat.is_empty() {
        return false;
    }
    if pat == "*" || pat == "**" || pat == "**/*" {
        return true;
    }
    // Convenience: bare extension pattern like "*.rs" matches files in any directory
    if pat.starts_with("*.") && !pat.contains('/') {
        let ext = &pat[1..]; // ".rs"
        return txt.ends_with(ext);
    }
    glob_match_rec(pat.as_bytes(), txt.as_bytes())
}

fn glob_match_rec(pat: &[u8], txt: &[u8]) -> bool {
    if pat.is_empty() {
        return txt.is_empty();
    }
    if pat.len() >= 2 && pat[0] == b'*' && pat[1] == b'*' {
        // Consume consecutive `*` and optional `/`
        let mut next = 2;
        while next < pat.len() && pat[next] == b'*' {
            next += 1;
        }
        if next < pat.len() && pat[next] == b'/' {
            // `**/` matches zero or more path segments
            if glob_match_rec(&pat[next + 1..], txt) {
                return true;
            }
            for i in 0..txt.len() {
                if txt[i] == b'/' && glob_match_rec(&pat[next + 1..], &txt[i + 1..]) {
                    return true;
                }
            }
            return false;
        } else {
            // Trailing `**` matches anything
            for i in 0..=txt.len() {
                if glob_match_rec(&pat[next..], &txt[i..]) {
                    return true;
                }
            }
            return false;
        }
    }
    if pat[0] == b'*' {
        // Single `*` matches any char except `/`
        if glob_match_rec(&pat[1..], txt) {
            return true;
        }
        if !txt.is_empty() && txt[0] != b'/' {
            return glob_match_rec(pat, &txt[1..]);
        }
        return false;
    }
    if pat[0] == b'?' {
        return !txt.is_empty() && txt[0] != b'/' && glob_match_rec(&pat[1..], &txt[1..]);
    }
    !txt.is_empty() && pat[0].eq_ignore_ascii_case(&txt[0]) && glob_match_rec(&pat[1..], &txt[1..])
}

/// Parses optional YAML frontmatter (`--- ... ---`) for `description`, `globs`, `alwaysApply`, `mode`.
fn parse_frontmatter(raw: &str) -> (String, Vec<String>, Option<bool>, Option<RuleTriggerMode>, String) {
    let trimmed = raw.trim_start_matches('\u{feff}');
    if !trimmed.starts_with("---") {
        return (String::new(), vec![], None, None, trimmed.trim().to_string());
    }
    let after_first = &trimmed[3..];
    let Some(rest) = after_first.strip_prefix('\n').or_else(|| after_first.strip_prefix("\r\n")) else {
        return (String::new(), vec![], None, None, trimmed.trim().to_string());
    };
    let mut end_idx = None;
    let mut offset = 0usize;
    for line in rest.split_inclusive('\n') {
        if line.trim() == "---" {
            end_idx = Some((offset, offset + line.len()));
            break;
        }
        offset += line.len();
    }
    let Some((fm_end, body_start)) = end_idx else {
        return (String::new(), vec![], None, None, trimmed.trim().to_string());
    };
    let fm = &rest[..fm_end];
    let body = rest[body_start..].trim().to_string();

    let mut description = String::new();
    let mut globs = Vec::new();
    let mut always_apply: Option<bool> = None;
    let mut mode: Option<RuleTriggerMode> = None;

    for line in fm.lines() {
        let l = line.trim();
        if l.is_empty() || l.starts_with('#') {
            continue;
        }
        if let Some((k, v)) = l.split_once(':') {
            let key = k.trim().to_ascii_lowercase();
            let val = v.trim().trim_matches('"').trim_matches('\'');
            match key.as_str() {
                "description" | "title" => description = val.to_string(),
                "alwaysapply" | "always_apply" => {
                    always_apply = match val.to_ascii_lowercase().as_str() {
                        "true" | "1" | "yes" => Some(true),
                        "false" | "0" | "no" => Some(false),
                        _ => None,
                    };
                }
                "mode" => {
                    mode = match val.to_ascii_lowercase().as_str() {
                        "always" => Some(RuleTriggerMode::Always),
                        "glob" | "auto" => Some(RuleTriggerMode::Glob),
                        "manual" => Some(RuleTriggerMode::Manual),
                        _ => None,
                    };
                }
                "globs" | "glob" => {
                    let clean = val.trim_start_matches('[').trim_end_matches(']');
                    for part in clean.split(',') {
                        let g = part.trim().trim_matches('"').trim_matches('\'');
                        if !g.is_empty() {
                            globs.push(g.to_string());
                        }
                    }
                }
                _ => {}
            }
        } else if let Some(item) = l.strip_prefix("- ") {
            let g = item.trim().trim_matches('"').trim_matches('\'');
            if !g.is_empty() && (g.contains('*') || g.contains('.') || g.contains('/')) {
                globs.push(g.to_string());
            }
        }
    }

    (description, globs, always_apply, mode, body)
}

/// Discovers and evaluates all project-native rule files in `cwd` against `context_files`.
pub fn evaluate_project_rules(
    cwd: &Path,
    context_files: &[String],
    budget_chars: usize,
) -> RulesEvalReport {
    let mut discovered = Vec::new();

    // 1. Standard root rule files (zero migration cost!)
    let root_files = [
        ("AGENTS.md", "AGENTS.md"),
        ("CLAUDE.md", "CLAUDE.md"),
        (".cursorrules", ".cursorrules"),
        (".windsurfrules", ".windsurfrules"),
        (".clinerules", ".clinerules"),
    ];
    for (rel, fmt) in root_files {
        let path = cwd.join(rel);
        if path.is_file() {
            if let Ok(raw) = fs::read_to_string(&path) {
                let (desc, globs, always_opt, mode_opt, body) = parse_frontmatter(&raw);
                if body.trim().is_empty() {
                    continue;
                }
                let trigger = mode_opt.unwrap_or_else(|| {
                    if !globs.is_empty() && always_opt != Some(true) {
                        RuleTriggerMode::Glob
                    } else {
                        RuleTriggerMode::Always
                    }
                });
                let char_count = body.chars().count();
                discovered.push(ProjectRule {
                    id: rel.to_string(),
                    source_format: fmt.to_string(),
                    rel_path: rel.to_string(),
                    description: if desc.is_empty() {
                        format!("仓库根规则 ({})", rel)
                    } else {
                        desc
                    },
                    trigger,
                    globs,
                    body,
                    char_count,
                    matched_files: vec![],
                    active: false,
                });
            }
        }
    }

    // 2. Directory-based scoped rules (`.xyzcode/rules/*.md`, `.cursor/rules/*.mdc|*.md`, `.windsurf/rules/*.md`)
    let rule_dirs = [
        (".xyzcode/rules", ".xyzcode/rules"),
        (".cursor/rules", ".cursor/rules"),
        (".windsurf/rules", ".windsurf/rules"),
    ];
    for (dir_rel, fmt) in rule_dirs {
        let dir = cwd.join(dir_rel);
        let Ok(rd) = fs::read_dir(&dir) else { continue };
        let mut files: Vec<_> = rd.flatten().map(|e| e.path()).collect();
        files.sort();
        for p in files {
            if !p.is_file() {
                continue;
            }
            let ext = p.extension().and_then(|s| s.to_str()).unwrap_or("").to_ascii_lowercase();
            if !matches!(ext.as_str(), "md" | "mdc" | "txt") {
                continue;
            }
            let Ok(raw) = fs::read_to_string(&p) else { continue };
            let (desc, globs, always_opt, mode_opt, body) = parse_frontmatter(&raw);
            if body.trim().is_empty() {
                continue;
            }
            let rel_path = p
                .strip_prefix(cwd)
                .unwrap_or(&p)
                .to_string_lossy()
                .replace('\\', "/");
            let trigger = mode_opt.unwrap_or_else(|| {
                if always_opt == Some(true) {
                    RuleTriggerMode::Always
                } else if !globs.is_empty() {
                    RuleTriggerMode::Glob
                } else if always_opt == Some(false) {
                    RuleTriggerMode::Manual
                } else {
                    RuleTriggerMode::Always
                }
            });
            let char_count = body.chars().count();
            discovered.push(ProjectRule {
                id: rel_path.clone(),
                source_format: fmt.to_string(),
                rel_path: rel_path.clone(),
                description: if desc.is_empty() {
                    p.file_stem()
                        .and_then(|s| s.to_str())
                        .unwrap_or("规则")
                        .to_string()
                } else {
                    desc
                },
                trigger,
                globs,
                body,
                char_count,
                matched_files: vec![],
                active: false,
            });
        }
    }

    // 3. Evaluate activation against `context_files` & assemble bounded prompt block
    let budget = budget_chars.max(1000);
    let mut total_active_chars = 0usize;
    let mut active_count = 0usize;
    let mut blocks = Vec::new();
    let mut over_budget = false;

    for rule in &mut discovered {
        match rule.trigger {
            RuleTriggerMode::Always => {
                rule.active = true;
            }
            RuleTriggerMode::Glob => {
                let mut hits = Vec::new();
                for f in context_files {
                    if rule.globs.iter().any(|g| glob_matches(g, f)) {
                        hits.push(f.clone());
                    }
                }
                if !hits.is_empty() {
                    rule.active = true;
                    rule.matched_files = hits;
                }
            }
            RuleTriggerMode::Manual => {
                rule.active = false;
            }
        }

        if rule.active {
            active_count += 1;
            let remaining = budget.saturating_sub(total_active_chars);
            total_active_chars += rule.char_count;
            if total_active_chars > budget {
                over_budget = true;
            }
            if remaining > 80 {
                let slice: String = rule.body.chars().take(remaining).collect();
                let trigger_note = if rule.matched_files.is_empty() {
                    rule.trigger.label().to_string()
                } else {
                    format!("命中: {}", rule.matched_files.iter().take(3).cloned().collect::<Vec<_>>().join(", "))
                };
                blocks.push(format!(
                    "### 规则 `{}` ({})\n{}",
                    rule.rel_path, trigger_note, slice
                ));
            }
        }
    }

    let estimated_tokens = (total_active_chars / 3).max(if total_active_chars > 0 { 1 } else { 0 });
    let prompt_block = if blocks.is_empty() {
        String::new()
    } else {
        format!(
            "【项目原生规则（自动兼容 AGENTS.md / .cursorrules / .xyzcode/rules，共命中 {} 条）】\n{}",
            active_count,
            blocks.join("\n\n")
        )
    };

    RulesEvalReport {
        discovered,
        active_count,
        total_active_chars,
        estimated_tokens,
        budget_chars: budget,
        over_budget,
        prompt_block,
    }
}

/// Creates a clean `.xyzcode/rules/<slug>.md` glob-triggered rule file in the workspace.
pub fn create_xyz_project_rule(
    cwd: &Path,
    name: &str,
    description: &str,
    globs: &[String],
    body: &str,
) -> Result<String, String> {
    let slug: String = name
        .trim()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c.to_ascii_lowercase() } else { '-' })
        .take(36)
        .collect();
    if slug.is_empty() {
        return Err("规则名称不能为空".into());
    }
    let dir = cwd.join(".xyzcode").join("rules");
    fs::create_dir_all(&dir).map_err(|e| format!("创建 .xyzcode/rules 目录失败: {}", e))?;
    let file_path = dir.join(format!("{}.md", slug));
    let mode_line = if globs.is_empty() { "always" } else { "glob" };
    let globs_line = if globs.is_empty() {
        String::new()
    } else {
        format!("globs: [{}]\n", globs.iter().map(|g| format!("\"{}\"", g.trim())).collect::<Vec<_>>().join(", "))
    };
    let content = format!(
        "---\ndescription: \"{}\"\nmode: {}\n{}---\n\n{}\n",
        description.trim().replace('"', "'"),
        mode_line,
        globs_line,
        body.trim()
    );
    fs::write(&file_path, content).map_err(|e| format!("写入规则文件失败: {}", e))?;
    Ok(format!(".xyzcode/rules/{}.md", slug))
}
