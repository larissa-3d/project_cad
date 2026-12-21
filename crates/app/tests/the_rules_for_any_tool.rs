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
//!   to run before a push — `agents_md_names_the_tests_that_enforce_the_rules`
//!   for the tests, `agents_md_says_which_commands_to_run_before_a_push` for the
//!   commands, read from `scripts/verify.sh` and tried on a fixture by
//!   `a_step_line_of_the_gate_script_gives_its_command`; the links it writes
//!   resolve, and it points at the index of the agents' pages, at the
//!   procedures and at the architecture —
//!   `every_relative_link_of_agents_md_resolves` and
//!   `agents_md_points_at_the_agents_index_the_procedures_and_the_architecture`,
//!   the first tried on a fixture by `a_link_to_nowhere_is_caught`
//! - a test fails when `CLAUDE.md` carries a rule `AGENTS.md` does not (a size
//!   bound or a check of the import line) —
//!   `claude_md_carries_no_rule_section_and_stays_small`, whose detection is
//!   tried on fixtures by `a_claude_md_with_a_rule_heading_back_in_it_is_caught`,
//!   `a_claude_md_with_an_anchor_sentence_back_in_it_is_caught` and
//!   `a_claude_md_over_the_size_bound_is_caught`
//! - Claude Code still loads the rules at the start of a session — no test: the
//!   `@AGENTS.md` import line is what it relies on, and the test of the import
//!   pins that line
//! - `language.rs` still points at a section that exists — generalised to every
//!   citation of a section of the rules file, under `.claude/`, under `docs/`
//!   and in the messages of `language.rs`:
//!   `every_citation_of_a_section_of_the_rules_names_one_that_exists`, whose
//!   parser is tried on fixtures by `a_section_of_claude_md_is_not_citable`,
//!   `a_section_of_agents_md_that_exists_is_let_through`,
//!   `a_section_of_agents_md_that_does_not_exist_is_caught`,
//!   `a_citation_through_a_link_to_nowhere_is_caught`,
//!   `a_citation_in_the_plain_form_is_read` and
//!   `a_reference_with_no_section_is_not_a_citation`
//!
//! The anchor sentences are copied from `CLAUDE.md` as it stood when #1226 was
//! opened, one per section, and a few more for the rules a section hides: the
//! merge rule, `CAO_SKIP_GATE`, the dependencies of the two domains, the
//! history, the line count and the question. Whitespace is normalised before they are compared,
//! so a sentence wrapped over two lines still counts. What this cannot tell: a
//! rule reworded in `CLAUDE.md` so that no anchor survives. The size bound is
//! what catches that, by leaving no room for a section.
//!
//! A citation is a file name followed, after an optional closing backtick and an
//! optional `](link)`, by a comma and a section: written between asterisks, or as
//! a capitalised word in the plain form `language.rs` uses. A mention with no
//! comma and no section is a reference, not a citation, and is left alone.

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

const ANCHOR_SENTENCES: [&str; 15] = [
    "for the whole picture before any structural change",
    "An issue is worked through `resolve-issue`.",
    "Everything a developer reads is in English.",
    "`larissa_part` never depends on a UI crate",
    "Which folder, what it may import",
    "One issue, one branch, one pull request.",
    "None of it governs this repository.",
    "Do not add a feature, a crate or an abstraction nobody asked for.",
    "No comments except for a non-obvious reason",
    "No pull request is merged without a human's word.",
    "`CAO_SKIP_GATE` belongs to the human",
    "take nothing but `glam` and `serde`",
    "Git history is not rewritten",
    "No line count in prose.",
    "Ask, at any point, when something is unclear",
];

const IMPORT_LINE: &str = "@AGENTS.md";

const CLAUDE_MD_SIZE_BOUND: usize = 1500;

const ENFORCING_TESTS: [&str; 4] = ["language.rs", "architecture.rs", "criteria.rs", "gate.rs"];

const COMMAND_RUN_BY_HAND: &str = "cargo test --workspace";

const RULES_FILES: [&str; 2] = ["CLAUDE.md", "AGENTS.md"];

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

#[test]
fn agents_md_names_the_tests_that_enforce_the_rules() {
    let agents = read_at_root("AGENTS.md");
    let tests_dir = workspace_root().join("crates/app/tests");

    let unnamed: Vec<&str> = ENFORCING_TESTS
        .iter()
        .copied()
        .filter(|name| !agents.contains(name))
        .collect();
    let absent: Vec<&str> = ENFORCING_TESTS
        .iter()
        .copied()
        .filter(|name| !tests_dir.join(name).is_file())
        .collect();

    assert!(
        absent.is_empty(),
        "these files are not under crates/app/tests/ any more: {absent:?}"
    );
    assert!(
        unnamed.is_empty(),
        "AGENTS.md has to name the tests that enforce the rules, and lacks: {unnamed:?}"
    );
}

#[test]
fn agents_md_says_which_commands_to_run_before_a_push() {
    let agents = normalised(&read_at_root("AGENTS.md"));
    let mut commands = commands_of_the_gate(&read_at_root("scripts/verify.sh"));
    assert!(
        !commands.is_empty(),
        "scripts/verify.sh runs no `step` any more, or the parser lost them"
    );
    commands.push(COMMAND_RUN_BY_HAND.to_string());

    let missing: Vec<&String> = commands
        .iter()
        .filter(|command| !agents.contains(command.as_str()))
        .collect();

    assert!(
        missing.is_empty(),
        "AGENTS.md has to say which commands to run before a push — those of \
         scripts/verify.sh and `{COMMAND_RUN_BY_HAND}` — and lacks: {missing:?}"
    );
}

#[test]
fn a_step_line_of_the_gate_script_gives_its_command() {
    let script = "step() {\n    title=$1\n}\n\
                  step 'format (cargo fmt --all fixes it)' cargo fmt --all --check\n\
                  step 'clippy (-D warnings)' cargo clippy --workspace -- -D warnings\n";

    assert_eq!(
        commands_of_the_gate(script),
        vec![
            "cargo fmt --all --check".to_string(),
            "cargo clippy --workspace -- -D warnings".to_string()
        ]
    );
}

#[test]
fn every_relative_link_of_agents_md_resolves() {
    let agents = read_at_root("AGENTS.md");

    let broken = broken_links(&agents, &workspace_root());

    assert!(
        broken.is_empty(),
        "AGENTS.md links to files that do not exist: {broken:?}"
    );
}

#[test]
fn a_link_to_nowhere_is_caught() {
    let text = "See [the page](docs/nowhere.md#part), [the web](https://example.org/x.md), \
                [here](#top) and [the glossary](docs/glossary.md).";

    let broken = broken_links(text, &workspace_root());

    assert_eq!(broken, vec!["docs/nowhere.md".to_string()]);
}

#[test]
fn agents_md_points_at_the_agents_index_the_procedures_and_the_architecture() {
    let agents = read_at_root("AGENTS.md");
    let targets = link_targets(&agents);

    for expected in [
        "docs/agents/README.md",
        "docs/agents/procedures/README.md",
        "docs/ARCHITECTURE.md",
    ] {
        assert!(
            targets.iter().any(|target| target == expected),
            "AGENTS.md has to link to {expected}, and links to {targets:?}"
        );
    }
}

#[test]
fn every_citation_of_a_section_of_the_rules_names_one_that_exists() {
    let root = workspace_root();
    let headings = headings_of(&read_at_root("AGENTS.md"));
    assert!(!headings.is_empty(), "AGENTS.md has no `## ` heading");

    let mut places = files_under(&root.join(".claude"));
    places.extend(files_under(&root.join("docs")));
    places.push(root.join("crates/app/tests/language.rs"));

    let mut complaints = Vec::new();
    for path in places {
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        let shown = path
            .strip_prefix(&root)
            .unwrap_or(&path)
            .display()
            .to_string();
        let base = path.parent().unwrap_or(&root);
        complaints.extend(citation_complaints(&text, &shown, base, &headings));
    }

    assert!(
        complaints.is_empty(),
        "a citation has to name a file that exists and, for AGENTS.md, one of its `## ` \
         headings; CLAUDE.md holds no section:\n{}",
        complaints.join("\n")
    );
}

#[test]
fn a_section_of_claude_md_is_not_citable() {
    let complaints = citation_complaints(
        "as `CLAUDE.md`, *Language*, says",
        "docs/x.md",
        &workspace_root().join("docs"),
        &["Language — not negotiable".to_string()],
    );

    assert_eq!(complaints.len(), 1, "{complaints:?}");
    assert!(
        complaints[0].starts_with("docs/x.md:1") && complaints[0].contains("holds no section"),
        "{}",
        complaints[0]
    );
}

#[test]
fn a_section_of_agents_md_that_exists_is_let_through() {
    let headings = [
        "Delivering".to_string(),
        "Language — not negotiable".to_string(),
    ];
    let text = "the rule: [`AGENTS.md`](../AGENTS.md),\n*Delivering*, and `AGENTS.md`, *Language*.";

    let complaints =
        citation_complaints(text, "docs/x.md", &workspace_root().join("docs"), &headings);

    assert!(complaints.is_empty(), "{complaints:?}");
}

#[test]
fn a_section_of_agents_md_that_does_not_exist_is_caught() {
    let headings = ["Delivering".to_string()];

    let complaints = citation_complaints(
        "`AGENTS.md`, *Nowhere*",
        "docs/x.md",
        &workspace_root().join("docs"),
        &headings,
    );

    assert_eq!(complaints.len(), 1, "{complaints:?}");
    assert!(complaints[0].contains("Nowhere"), "{}", complaints[0]);
}

#[test]
fn a_citation_through_a_link_to_nowhere_is_caught() {
    let headings = ["Delivering".to_string()];

    let complaints = citation_complaints(
        "[`AGENTS.md`](nowhere/AGENTS.md), *Delivering*",
        "docs/x.md",
        &workspace_root().join("docs"),
        &headings,
    );

    assert_eq!(complaints.len(), 1, "{complaints:?}");
    assert!(
        complaints[0].contains("nowhere/AGENTS.md"),
        "{}",
        complaints[0]
    );
}

#[test]
fn a_citation_in_the_plain_form_is_read() {
    let headings = ["Language — not negotiable".to_string()];
    let base = workspace_root();

    let of_claude = citation_complaints(
        "see CLAUDE.md, Language. The rest",
        "a.rs",
        &base,
        &headings,
    );
    let of_agents = citation_complaints(
        "see AGENTS.md, Language. The rest",
        "a.rs",
        &base,
        &headings,
    );

    assert_eq!(of_claude.len(), 1, "{of_claude:?}");
    assert!(of_agents.is_empty(), "{of_agents:?}");
}

#[test]
fn a_reference_with_no_section_is_not_a_citation() {
    let text = "as CLAUDE.md says about `context7`, [`CLAUDE.md`](CLAUDE.md) says it; \
                a rule already written in `CLAUDE.md` that the code breaks; \
                see ../CLAUDE.md, which is old, and AGENTS.md, but not here";

    let complaints = citation_complaints(text, "a.md", &workspace_root(), &[]);

    assert!(complaints.is_empty(), "{complaints:?}");
}

struct Citation {
    file: &'static str,
    section: String,
    link: Option<String>,
    line: usize,
}

fn citations_in(text: &str) -> Vec<Citation> {
    let mut found = Vec::new();
    for file in RULES_FILES {
        for (at, _) in text.match_indices(file) {
            if text[..at].ends_with('/') {
                continue;
            }
            let mut rest = &text[at + file.len()..];
            rest = rest.strip_prefix('`').unwrap_or(rest);
            let mut link = None;
            if let Some(after) = rest.strip_prefix("](") {
                let Some(end) = after.find(')') else {
                    continue;
                };
                link = Some(after[..end].to_string());
                rest = &after[end + 1..];
            }
            let Some(rest) = rest.strip_prefix(',') else {
                continue;
            };
            let rest = rest.trim_start();
            let section = if let Some(italic) = rest.strip_prefix('*') {
                match italic.find('*') {
                    Some(end) => italic[..end].to_string(),
                    None => continue,
                }
            } else if rest.chars().next().is_some_and(char::is_uppercase) {
                rest.chars().take_while(|c| c.is_alphabetic()).collect()
            } else {
                continue;
            };
            found.push(Citation {
                file,
                section,
                link,
                line: text[..at].matches('\n').count() + 1,
            });
        }
    }
    found.sort_by_key(|citation| citation.line);
    found
}

fn citation_complaints(
    text: &str,
    shown: &str,
    base: &Path,
    agents_headings: &[String],
) -> Vec<String> {
    let mut complaints = Vec::new();
    for citation in citations_in(text) {
        let place = format!("{shown}:{}", citation.line);
        let cited = format!("{}, {}", citation.file, citation.section);
        if let Some(link) = &citation.link
            && !base.join(link).is_file()
        {
            complaints.push(format!(
                "{place}: \"{cited}\" links to {link}, which is not a file"
            ));
        }
        if citation.file == "CLAUDE.md" {
            complaints.push(format!(
                "{place}: \"{cited}\" — CLAUDE.md holds no section; the rules are in AGENTS.md"
            ));
        } else if !agents_headings
            .iter()
            .any(|heading| heading.starts_with(&citation.section))
        {
            complaints.push(format!(
                "{place}: \"{cited}\" — AGENTS.md has no `## ` heading starting with \"{}\"",
                citation.section
            ));
        }
    }
    complaints
}

fn headings_of(document: &str) -> Vec<String> {
    document
        .lines()
        .filter_map(|line| line.strip_prefix("## "))
        .map(|title| title.trim_end().to_string())
        .collect()
}

fn files_under(dir: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let Ok(entries) = fs::read_dir(dir) else {
        return files;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name();
        if path.is_dir() {
            if name != "superpowers" && name != "worktrees" {
                files.extend(files_under(&path));
            }
        } else {
            files.push(path);
        }
    }
    files.sort();
    files
}

fn commands_of_the_gate(script: &str) -> Vec<String> {
    script
        .lines()
        .filter_map(|line| line.trim().strip_prefix("step '"))
        .filter_map(|after| after.split_once('\'').map(|(_, command)| command.trim()))
        .map(str::to_string)
        .collect()
}

fn link_targets(document: &str) -> Vec<String> {
    document
        .split("](")
        .skip(1)
        .filter_map(|after| after.split_once(')').map(|(target, _)| target))
        .map(|target| target.split('#').next().unwrap_or("").to_string())
        .collect()
}

fn broken_links(document: &str, root: &Path) -> Vec<String> {
    link_targets(document)
        .into_iter()
        .filter(|target| !target.is_empty() && !target.contains("://"))
        .filter(|target| !root.join(target).exists())
        .collect()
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

    let characters = claude.chars().count();
    if characters > CLAUDE_MD_SIZE_BOUND {
        complaints.push(format!(
            "CLAUDE.md is {characters} characters, over the bound of {CLAUDE_MD_SIZE_BOUND}"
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
