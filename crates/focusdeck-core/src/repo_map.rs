//! P2-8 (Part A): 100% Pure-Rust Zero-Dependency Architectural RepoMap Indexer.
//!
//! XyzCode RepoMap — built in ~150 lines of fast Pure Rust with ZERO
//! C/Tree-sitter dependencies:
//! - Scans `.rs`, `.ts`, `.tsx`, `.js`, `.jsx`, `.py`, `.go`, `.java`, `.cs` across the workspace
//! - Extracts high-signal public declarations (`pub fn`, `pub struct`, `pub enum`, `pub trait`,
//!   `export function`, `export class`, `export interface`, `def `, `class `, `func `)
//! - Ranks files by Git dirty status (recently edited files first!) + symbol density
//! - Compacts into a < 1,500-token architectural skeleton ready for 1-click prompt attachment!

use crate::git::list_dirty_paths;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::path::Path;

pub const DEFAULT_REPOMAP_MAX_CHARS: usize = 4_500;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RepoFileSymbols {
    pub rel_path: String,
    pub is_dirty: bool,
    pub symbols: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RepoMapSummary {
    pub files_scanned: usize,
    pub files_included: usize,
    pub symbols_extracted: usize,
    pub estimated_tokens: usize,
    pub entries: Vec<RepoFileSymbols>,
    pub markdown: String,
}

fn is_supported_code_ext(ext: &str) -> bool {
    matches!(
        ext,
        "rs" | "ts" | "tsx" | "js" | "jsx" | "py" | "go" | "java" | "cs" | "kt" | "swift" | "cpp" | "h"
    )
}

fn extract_symbols_for_file(ext: &str, content: &str) -> Vec<String> {
    let clean_content = content.trim_start_matches('\u{feff}');
    let mut out = Vec::new();
    for raw_line in clean_content.lines().take(600) {
        if out.len() >= 18 {
            break;
        }
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with("//") || line.starts_with('#') || line.starts_with("/*") {
            continue;
        }
        let matched = match ext {
            "rs" => {
                line.starts_with("pub fn ")
                    || line.starts_with("pub async fn ")
                    || line.starts_with("pub struct ")
                    || line.starts_with("pub enum ")
                    || line.starts_with("pub trait ")
                    || line.starts_with("pub(crate) fn ")
                    || line.starts_with("pub(crate) struct ")
                    || line.starts_with("pub(crate) enum ")
            }
            "ts" | "tsx" | "js" | "jsx" => {
                line.starts_with("export function ")
                    || line.starts_with("export async function ")
                    || line.starts_with("export class ")
                    || line.starts_with("export interface ")
                    || line.starts_with("export type ")
                    || line.starts_with("export const ")
            }
            "py" => {
                (line.starts_with("def ") && !line.starts_with("def _"))
                    || line.starts_with("async def ")
                    || line.starts_with("class ")
            }
            "go" => {
                line.starts_with("func ")
                    || (line.starts_with("type ") && (line.contains(" struct") || line.contains(" interface")))
            }
            "java" | "cs" => {
                line.starts_with("public class ")
                    || line.starts_with("public interface ")
                    || line.starts_with("public record ")
                    || line.starts_with("public enum ")
                    || line.starts_with("public static ")
            }
            "kt" => {
                line.starts_with("class ")
                    || line.starts_with("data class ")
                    || line.starts_with("sealed class ")
                    || line.starts_with("interface ")
                    || line.starts_with("object ")
                    || line.starts_with("fun ")
                    || line.starts_with("public class ")
                    || line.starts_with("public interface ")
                    || line.starts_with("public fun ")
            }
            "swift" => {
                line.starts_with("func ")
                    || line.starts_with("public func ")
                    || line.starts_with("class ")
                    || line.starts_with("public class ")
                    || line.starts_with("struct ")
                    || line.starts_with("public struct ")
                    || line.starts_with("protocol ")
                    || line.starts_with("enum ")
            }
            _ => line.starts_with("class ") || line.starts_with("struct "),
        };
        if matched {
            let clean = line
                .split('{')
                .next()
                .unwrap_or(line)
                .trim()
                .chars()
                .take(76)
                .collect::<String>();
            if !clean.is_empty() && !out.contains(&clean) {
                out.push(clean);
            }
        }
    }
    out
}

/// Builds a compact architectural RepoMap (< 1,500 tokens) directly in Pure Rust.
pub fn build_repo_map(cwd: &Path, max_chars: usize) -> RepoMapSummary {
    let dirty_set: HashSet<String> = list_dirty_paths(cwd).into_iter().collect();

    let mut files = Vec::new();
    fn walk(root: &Path, dir: &Path, depth: usize, out: &mut Vec<(String, std::path::PathBuf, String)>) {
        if depth > 5 || out.len() >= 320 {
            return;
        }
        let Ok(rd) = fs::read_dir(dir) else { return };
        let mut entries: Vec<_> = rd.flatten().collect();
        entries.sort_by_key(|e| e.file_name());
        for e in entries {
            if out.len() >= 320 {
                break;
            }
            let name = e.file_name().to_string_lossy().to_string();
            if matches!(
                name.as_str(),
                ".git" | "target" | "node_modules" | "dist" | "build" | ".next" | ".focusdeck-worktrees" | "__pycache__"
            ) {
                continue;
            }
            let p = e.path();
            if p.is_dir() {
                walk(root, &p, depth + 1, out);
            } else {
                let ext = p
                    .extension()
                    .and_then(|s| s.to_str())
                    .unwrap_or("")
                    .to_ascii_lowercase();
                if is_supported_code_ext(&ext) {
                    if let Ok(rel) = p.strip_prefix(root) {
                        let rel_s = rel.to_string_lossy().replace('\\', "/");
                        if !crate::hybrid_review::is_unconditional_secret_path(&rel_s) {
                            out.push((rel_s, p, ext));
                        }
                    }
                }
            }
        }
    }
    walk(cwd, cwd, 0, &mut files);

    let files_scanned = files.len();
    let mut parsed: Vec<RepoFileSymbols> = Vec::new();
    for (rel, path, ext) in files {
        let Ok(meta) = fs::metadata(&path) else { continue };
        if meta.len() > 220_000 {
            continue;
        }
        let Ok(content) = fs::read_to_string(&path) else { continue };
        let symbols = extract_symbols_for_file(&ext, &content);
        if !symbols.is_empty() {
            let is_dirty = dirty_set.contains(&rel);
            parsed.push(RepoFileSymbols {
                rel_path: rel,
                is_dirty,
                symbols,
            });
        }
    }

    // Prioritize dirty/active files first, then high-signal entry/module files
    parsed.sort_by(|a, b| {
        b.is_dirty
            .cmp(&a.is_dirty)
            .then_with(|| b.symbols.len().cmp(&a.symbols.len()))
            .then_with(|| a.rel_path.cmp(&b.rel_path))
    });

    let budget = max_chars.max(600);
    let mut md = String::from("【RepoMap 仓库代码骨架索引（零依赖纯 Rust 提取）】\n");
    let mut included_entries = Vec::new();
    let mut total_symbols = 0usize;

    for item in parsed {
        let mut block = format!(
            "- `{}`{}\n",
            item.rel_path,
            if item.is_dirty { " [已改]" } else { "" }
        );
        for sym in item.symbols.iter().take(8) {
            block.push_str(&format!("  · {}\n", sym));
        }
        if md.chars().count() + block.chars().count() > budget && !included_entries.is_empty() {
            break;
        }
        total_symbols += item.symbols.len().min(8);
        md.push_str(&block);
        included_entries.push(item);
    }

    let chars = md.chars().count();
    RepoMapSummary {
        files_scanned,
        files_included: included_entries.len(),
        symbols_extracted: total_symbols,
        estimated_tokens: (chars / 3).max(1),
        entries: included_entries,
        markdown: md.trim().to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_symbols_strips_bom_and_handles_swift_kotlin() {
        let rs_bom = "\u{feff}pub fn boot() {}\npub struct App {}\n";
        let syms_rs = extract_symbols_for_file("rs", rs_bom);
        assert!(syms_rs.iter().any(|s| s.starts_with("pub fn boot")));

        let sw = extract_symbols_for_file("swift", "func render() {}\nstruct Card {}\n");
        assert!(sw.iter().any(|s| s.starts_with("func render")));

        let kt = extract_symbols_for_file("kt", "data class User(val id: Int)\nfun fetch() {}\n");
        assert!(kt.iter().any(|s| s.starts_with("data class User")));
        assert!(kt.iter().any(|s| s.starts_with("fun fetch")));
    }
}
