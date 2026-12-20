//! The rules of the repository live in `AGENTS.md`, which any tool reads;
//! `CLAUDE.md` only imports it.
//!
//! Closes #1226.
//! - `AGENTS.md` exists at the root and holds the rules `CLAUDE.md` holds today,
//!   as slimmed by #1225 — `agents_md_carries_every_rule_section_and_its_anchor_sentence`
//! - `CLAUDE.md` imports `AGENTS.md` and says nothing the other does not —
//!   `claude_md_imports_agents_md_on_a_line_of_its_own` for the import, and
//!   `claude_md_carries_no_rule_section_and_stays_small` for the rest
//! - `AGENTS.md` names the tests that enforce the rules and says which commands
//!   to run before a push — no test: held by a second test added next in this
//!   branch
//! - a test fails when `CLAUDE.md` carries a rule `AGENTS.md` does not (a size
//!   bound or a check of the import line) —
//!   `claude_md_carries_no_rule_section_and_stays_small`, whose detection is
//!   tried on fixtures by `a_claude_md_with_a_rule_heading_back_in_it_is_caught`,
//!   `a_claude_md_with_an_anchor_sentence_back_in_it_is_caught` and
//!   `a_claude_md_over_the_size_bound_is_caught`
//! - Claude Code still loads the rules at the start of a session — no test: the
//!   `@AGENTS.md` import line is what it relies on, and the test of the import
//!   pins that line
//! - `language.rs` still points at a section that exists — no test: held by a
//!   second test added next in this branch
//!
//! The anchor sentences are copied from `CLAUDE.md` as it stood when #1226 was
//! opened, one per section. Whitespace is normalised before they are compared,
//! so a sentence wrapped over two lines still counts. What this cannot tell: a
//! rule reworded in `CLAUDE.md` so that no anchor survives. The size bound is
//! what catches that, by leaving no room for a section.

use std::fs;
use std::path::{Path, PathBuf};

const RULE_SECTIONS: [&str; 8] = [
    "How to work",
    "Language — not negotiable",
    "Modularity — not negotiable",
    "Where a file goes",
    "Delivering",
    "Rules that do not apply here",
    "Scope",
    "Style",
];

const ANCHOR_SENTENCES: [&str; 9] = [
    "for the whole picture before any structural change",
    "An issue is worked through `resolve-issue`.",
    "Everything a developer reads is in English.",
    "`larissa_part` never depends on a UI crate",
    "Which folder, what it may import",
    "One issue, one branch, one pull request.",
    "None of it governs this repository.",
    "Do not add a feature, a crate or an abstraction nobody asked for.",
    "No comments except for a non-obvious reason",
];

const IMPORT_LINE: &str = "@AGENTS.md";

const CLAUDE_MD_SIZE_BOUND: usize = 2500;

#[test]
fn agents_md_carries_every_rule_section_and_its_anchor_sentence() {
    let agents = read_at_root("AGENTS.md");
    let flat = normalised(&agents);

    let missing_sections: Vec<&str> = RULE_SECTIONS
        .iter()
        .copied()
        .filter(|section| !has_heading(&agents, section))
        .collect();
    let missing_sentences: Vec<&str> = ANCHOR_SENTENCES
        .iter()
        .copied()
        .filter(|sentence| !flat.contains(*sentence))
        .collect();

    assert!(
        missing_sections.is_empty(),
        "AGENTS.md has to carry these rule sections as `## ` headings: {missing_sections:?}"
    );
    assert!(
        missing_sentences.is_empty(),
        "AGENTS.md has to carry the rules CLAUDE.md held, and lacks: {missing_sentences:?}"
    );
}

#[test]
fn claude_md_imports_agents_md_on_a_line_of_its_own() {
    let claude = read_at_root("CLAUDE.md");

    assert!(
        claude.lines().any(|line| line == IMPORT_LINE),
        "CLAUDE.md has to hold the line `{IMPORT_LINE}` on its own, which is how Claude \
         Code loads AGENTS.md at the start of a session"
    );
}

#[test]
fn claude_md_carries_no_rule_section_and_stays_small() {
    let claude = read_at_root("CLAUDE.md");

    let complaints = rules_back_in(&claude);

    assert!(
        complaints.is_empty(),
        "CLAUDE.md says what AGENTS.md says; a rule is written in one place, \
         AGENTS.md:\n{}",
        complaints.join("\n")
    );
}

#[test]
fn a_claude_md_with_a_rule_heading_back_in_it_is_caught() {
    let claude = "@AGENTS.md\n\n## Language — not negotiable\n\nSomething.\n";

    let complaints = rules_back_in(claude);

    assert_eq!(complaints.len(), 1, "{complaints:?}");
    assert!(
        complaints[0].contains("Language — not negotiable"),
        "{}",
        complaints[0]
    );
}

#[test]
fn a_claude_md_with_an_anchor_sentence_back_in_it_is_caught() {
    let claude =
        "@AGENTS.md\n\nDo not add a feature, a crate or an\nabstraction nobody asked for.\n";

    let complaints = rules_back_in(claude);

    assert_eq!(complaints.len(), 1, "{complaints:?}");
    assert!(
        complaints[0].contains("abstraction nobody asked for"),
        "{}",
        complaints[0]
    );
}

#[test]
fn a_claude_md_over_the_size_bound_is_caught() {
    let claude = format!("@AGENTS.md\n\n{}\n", "Some prose. ".repeat(300));

    let complaints = rules_back_in(&claude);

    assert_eq!(complaints.len(), 1, "{complaints:?}");
    assert!(
        complaints[0].contains(&CLAUDE_MD_SIZE_BOUND.to_string()),
        "{}",
        complaints[0]
    );
}

fn rules_back_in(claude: &str) -> Vec<String> {
    let mut complaints = Vec::new();

    for section in RULE_SECTIONS {
        if has_heading(claude, section) {
            complaints.push(format!("CLAUDE.md has the heading `## {section}`"));
        }
    }

    let flat = normalised(claude);
    for sentence in ANCHOR_SENTENCES {
        if flat.contains(sentence) {
            complaints.push(format!("CLAUDE.md says \"{sentence}\""));
        }
    }

    if claude.len() > CLAUDE_MD_SIZE_BOUND {
        complaints.push(format!(
            "CLAUDE.md is {} characters, over the bound of {CLAUDE_MD_SIZE_BOUND}",
            claude.len()
        ));
    }

    complaints
}

fn has_heading(document: &str, title: &str) -> bool {
    let heading = format!("## {title}");
    document.lines().any(|line| line.trim_end() == heading)
}

fn normalised(document: &str) -> String {
    document.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn read_at_root(name: &str) -> String {
    let path = workspace_root().join(name);
    fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("{} cannot be read: {error}", path.display()))
}

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("the workspace root, two levels above crates/app")
        .to_path_buf()
}
