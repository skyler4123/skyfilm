//! Design-token guard.
//!
//! Scans the app's Tera templates, JavaScript, and Rust for raw Tailwind
//! palette classes, arbitrary colors, `dark:` color overrides, and literal
//! inline colors. The policy and the token map live in `DESIGN.md`.
//!
//! Run just this guard with:
//!
//! ```sh
//! cargo test --test styling
//! ```

use std::fs;
use std::path::{Path, PathBuf};

use regex::Regex;

const SCAN_ROOTS: &[&str] = &["assets/views", "assets/static/javascript", "src"];
const SCAN_EXTENSIONS: &[&str] = &["html", "js", "rs"];
/// A class token starts at the beginning of a line or after a delimiter. The
/// delimiter is not part of the captured class.
const PREFIX: &str = r#"(?:^|[\s"'`=;:,{(\[])"#;

struct Rule {
    name: &'static str,
    hint: &'static str,
    regex: Regex,
}

fn rules() -> Vec<Rule> {
    let color_utility = r"(?:bg|text|border|ring|divide|fill|stroke|from|via|to|outline|shadow|decoration|placeholder|accent|caret)";
    let palette = r"(?:white|black|slate|gray|zinc|neutral|stone|red|orange|amber|yellow|lime|green|emerald|teal|cyan|sky|blue|indigo|violet|purple|fuchsia|pink|rose)";
    let semantic = r"(?:primary-foreground|primary|success-foreground|success|warning-foreground|warning|danger-foreground|danger|info-foreground|info|background|card|muted-foreground|muted|line|overlay-foreground|overlay|foreground)";
    let arbitrary_color = r"(?:#[0-9a-fA-F]{3,8}|rgba?\(|hsla?\(|hwb\(|oklch\(|oklab\(|lab\(|lch\(|color-mix\(|light-dark\()";

    vec![
        Rule {
            name: "raw palette class",
            hint: "map it to a semantic token in DESIGN.md",
            regex: Regex::new(&format!(
                r"{PREFIX}((?:[a-z0-9_-]+:)*{color_utility}-{palette}(?:-\d{{1,3}})?(?:/\d+)?)\b"
            ))
            .expect("raw palette regex should compile"),
        },
        Rule {
            name: "arbitrary color",
            hint: "use a semantic token or the opacity modifier instead",
            regex: Regex::new(&format!(
                r"{PREFIX}((?:[a-z0-9_-]+:)*{color_utility}-\[[^\]]*{arbitrary_color}[^\]]*\])"
            ))
            .expect("arbitrary color regex should compile"),
        },
        Rule {
            name: "dark: color",
            hint: "remove dark:; the CSS variable already switches with the theme",
            regex: Regex::new(&format!(
                r"{PREFIX}((?:[a-z0-9_-]+:)*dark:(?:[a-z0-9_-]+:)*{color_utility}-{semantic}(?:/\d+)?)\b"
            ))
            .expect("dark color regex should compile"),
        },
        Rule {
            name: "literal inline color",
            hint: "use a semantic token; literal colors bypass the theme",
            regex: Regex::new(&format!(
                r"\b((?:color|background(?:-color)?|border(?:-[a-z]+)?-color|fill|stroke)\s*:\s*{arbitrary_color})"
            ))
            .expect("inline color regex should compile"),
        },
    ]
}

fn is_scanned_file(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| SCAN_EXTENSIONS.contains(&extension))
}

fn collect_files(root: &Path, files: &mut Vec<PathBuf>) {
    let entries = fs::read_dir(root)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", root.display()));

    for entry in entries {
        let entry = entry
            .unwrap_or_else(|error| panic!("cannot read an entry in {}: {error}", root.display()));
        let path = entry.path();
        let file_type = entry
            .file_type()
            .unwrap_or_else(|error| panic!("cannot inspect {}: {error}", path.display()));

        if file_type.is_dir() {
            collect_files(&path, files);
        } else if file_type.is_file() && is_scanned_file(&path) {
            files.push(path);
        }
    }
}

/// Comments are allowed to name the classes the guard bans. Skip lines that
/// are entirely a comment; inline code is still scanned.
fn is_comment_only(line: &str) -> bool {
    let trimmed = line.trim_start();

    trimmed.starts_with("//")
        || trimmed.starts_with("/*")
        || trimmed.starts_with('*')
        || trimmed.starts_with("<!--")
        || trimmed.starts_with("{#")
}

#[test]
fn design_tokens_are_semantic() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let rules = rules();
    let mut files = Vec::new();

    for scan_root in SCAN_ROOTS {
        collect_files(&root.join(scan_root), &mut files);
    }
    files.sort();

    let mut violations = Vec::new();

    for file in files {
        let relative = file.strip_prefix(root).unwrap_or(file.as_path());
        let contents = fs::read_to_string(&file)
            .unwrap_or_else(|error| panic!("cannot read {}: {error}", file.display()));

        for (index, line) in contents.lines().enumerate() {
            if is_comment_only(line) {
                continue;
            }

            for rule in &rules {
                for captures in rule.regex.captures_iter(line) {
                    let Some(found) = captures.get(1) else {
                        continue;
                    };

                    let path = relative.display();
                    let line = index + 1;
                    let name = rule.name;
                    let hint = rule.hint;
                    let found = found.as_str();
                    violations.push(format!("{path}:{line}: {name}: `{found}`\n    {hint}"));
                }
            }
        }
    }

    let count = violations.len();
    let details = violations.join("\n\n");

    assert!(
        violations.is_empty(),
        "design-token guard failed with {count} violation(s):\n\n{details}\n\n\
         Read DESIGN.md for the token map and canonical snippets."
    );
}
