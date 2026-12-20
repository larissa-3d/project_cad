//! The tree an agent walks in `docs/agents/`: an index, a page per crate, a
//! page per subject. This file keeps the tree honest: a link that leads
//! nowhere, a page nobody reaches and a page too long to read at once each fail
//! a test, the way a dead path in `docs/code-map.md` would have silently
//! misled an agent.
//!
//! Closes #1230.
//! - `docs/agents/README.md` is the index; each crate has its index page under
//!   it, even if its subjects are empty yet —
//!   `every_crate_has_an_index_page_linked_from_the_agents_index`
//! - a dead link fails — `a_link_to_a_file_that_does_not_exist_is_reported`
//! - a page unreachable from the index fails —
//!   `a_page_no_link_leads_to_is_reported`
//! - a page of the tree over a stated size fails —
//!   `a_page_over_the_size_an_agent_reads_at_once_is_reported`
//! - the tree as it stands passes every check above —
//!   `the_agents_docs_tree_has_no_dead_link_no_orphan_and_no_page_too_long`
//! - `language.rs` passes on the new names; file names are English and
//!   snake_case — no test: `language.rs` holds it in the gate, on every file
//!   the tree will ever contain
//! - `AGENTS.md` and `CLAUDE.md` point at `docs/agents/README.md` for where to
//!   read — `claude_md_points_at_the_agents_index`; `AGENTS.md` is #1226's to
//!   carry and does not exist yet, so nothing here asserts on it
//!
//! A link is the markdown inline form `[text](target)`. A target with a scheme
//! (`https:`, `mailto:`) or made of an anchor alone is not a file and is left
//! alone; a `#fragment` after a path is cut off before the file is looked for;
//! a relative target is resolved from the folder of the page that holds it. A
//! link may leave the tree, `../../code-map.md` for instance, provided it
//! lands on a file that exists.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

/// About four thousand tokens: what an agent reads in one call without paging.
/// The pages this tree replaces weigh 170 to 250 KB each, which no single read
/// can hold, and which is how an agent ended up grepping them instead.
const MOST_BYTES_A_PAGE_MAY_HOLD: usize = 16 * 1024;

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("the workspace root, two levels above crates/app")
        .to_path_buf()
}

fn pages_under(folder: &Path) -> Vec<PathBuf> {
    let mut pages = Vec::new();
    let Ok(entries) = fs::read_dir(folder) else {
        return pages;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            pages.extend(pages_under(&path));
        } else if path.extension().is_some_and(|extension| extension == "md") {
            pages.push(path);
        }
    }
    pages.sort();
    pages
}

fn link_targets(text: &str) -> Vec<String> {
    let mut targets = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find("](") {
        rest = &rest[start + 2..];
        let Some(end) = rest.find(')') else {
            break;
        };
        let target = rest[..end].split_whitespace().next().unwrap_or("");
        targets.push(target.to_string());
        rest = &rest[end..];
    }
    targets
}

fn is_a_file_link(target: &str) -> bool {
    let has_a_scheme = target
        .split_once(':')
        .is_some_and(|(scheme, _)| !scheme.is_empty() && !scheme.contains(['/', '#', '.']));
    !target.is_empty() && !target.starts_with('#') && !has_a_scheme
}

fn file_a_link_leads_to(page: &Path, target: &str) -> Option<PathBuf> {
    let path_part = target.split('#').next().unwrap_or("");
    let folder = page.parent()?;
    fs::canonicalize(folder.join(path_part))
        .ok()
        .filter(|resolved| resolved.is_file())
}

fn relative_name(agents_dir: &Path, page: &Path) -> String {
    page.strip_prefix(agents_dir)
        .unwrap_or(page)
        .display()
        .to_string()
}

fn problems_in(agents_dir: &Path) -> Vec<String> {
    let mut problems = Vec::new();
    let root = fs::canonicalize(agents_dir).unwrap_or_else(|_| agents_dir.to_path_buf());
    let index = root.join("README.md");
    if !index.is_file() {
        problems.push(format!(
            "the index {} does not exist",
            index.strip_prefix(&root).unwrap_or(&index).display()
        ));
        return problems;
    }

    let pages: Vec<PathBuf> = pages_under(&root);
    let in_the_tree: BTreeSet<PathBuf> = pages.iter().cloned().collect();
    let mut reached: BTreeSet<PathBuf> = BTreeSet::new();
    let mut to_visit = vec![index.clone()];
    reached.insert(index);

    while let Some(page) = to_visit.pop() {
        let text = fs::read_to_string(&page).unwrap_or_default();
        for target in link_targets(&text)
            .into_iter()
            .filter(|target| is_a_file_link(target))
        {
            match file_a_link_leads_to(&page, &target) {
                None => problems.push(format!(
                    "{} links to {target}, which is not a file",
                    relative_name(&root, &page)
                )),
                Some(landing) => {
                    if in_the_tree.contains(&landing) && reached.insert(landing.clone()) {
                        to_visit.push(landing);
                    }
                }
            }
        }
    }

    for page in &pages {
        if !reached.contains(page) {
            problems.push(format!(
                "{} is not reached by any link from README.md",
                relative_name(&root, page)
            ));
        }
        let size = fs::metadata(page)
            .map(|meta| meta.len() as usize)
            .unwrap_or(0);
        if size > MOST_BYTES_A_PAGE_MAY_HOLD {
            problems.push(format!(
                "{} holds {size} bytes, over the {MOST_BYTES_A_PAGE_MAY_HOLD} a page may hold",
                relative_name(&root, page)
            ));
        }
    }
    problems
}

struct Fixture {
    root: PathBuf,
}

impl Fixture {
    fn holding(name: &str, files: &[(&str, String)]) -> Fixture {
        let root = std::env::temp_dir().join(format!(
            "larissa_agents_docs_tree_{name}_{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        for (path, content) in files {
            let file = root.join("agents").join(path);
            fs::create_dir_all(file.parent().expect("a file sits in a folder"))
                .expect("create the fixture folder");
            fs::write(&file, content).expect("write the fixture page");
        }
        Fixture { root }
    }
}

impl Fixture {
    fn agents(&self) -> PathBuf {
        self.root.join("agents")
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn page(text: &str) -> String {
    text.to_string()
}

#[test]
fn a_tree_whose_links_all_lead_somewhere_and_whose_pages_are_all_reached_has_no_problem() {
    let fixture = Fixture::holding(
        "clean",
        &[
            (
                "README.md",
                page(
                    "Read [the solid](solid/README.md) or [the web](https://example.org/x) or [up](#top) or [mail](mailto:a@b.c).",
                ),
            ),
            (
                "solid/README.md",
                page("Back to [the index](../README.md#top), then [faces](faces.md \"title\")."),
            ),
            ("solid/faces.md", page("See [the map](../../outside.md).")),
            ("../outside.md", page("A page outside the tree.")),
        ],
    );

    let problems = problems_in(&fixture.agents());

    assert!(problems.is_empty(), "a clean tree reported {problems:?}");
}

#[test]
fn a_link_to_a_file_that_does_not_exist_is_reported() {
    let fixture = Fixture::holding(
        "dead_link",
        &[
            ("README.md", page("Read [the solid](solid/README.md).")),
            ("solid/README.md", page("See [the faces](faces.md).")),
        ],
    );

    let problems = problems_in(&fixture.agents());

    assert_eq!(problems.len(), 1, "expected one problem, got {problems:?}");
    assert!(
        problems[0].contains("solid/README.md") && problems[0].contains("faces.md"),
        "the report must name the page and the dead target: {problems:?}"
    );
}

#[test]
fn a_page_no_link_leads_to_is_reported() {
    let fixture = Fixture::holding(
        "orphan",
        &[
            ("README.md", page("Read [the solid](solid/README.md).")),
            ("solid/README.md", page("Nothing below.")),
            ("solid/forgotten.md", page("Nobody links here.")),
        ],
    );

    let problems = problems_in(&fixture.agents());

    assert_eq!(problems.len(), 1, "expected one problem, got {problems:?}");
    assert!(
        problems[0].contains("solid/forgotten.md"),
        "the report must name the orphan: {problems:?}"
    );
}

#[test]
fn a_page_linked_only_from_another_orphan_is_still_unreachable() {
    let fixture = Fixture::holding(
        "orphan_chain",
        &[
            ("README.md", page("Nothing.")),
            ("a.md", page("See [b](b.md).")),
            ("b.md", page("See [a](a.md).")),
        ],
    );

    let problems = problems_in(&fixture.agents());

    assert_eq!(problems.len(), 2, "expected two problems, got {problems:?}");
}

#[test]
fn a_page_over_the_size_an_agent_reads_at_once_is_reported() {
    let fixture = Fixture::holding(
        "too_long",
        &[
            ("README.md", page("Read [the solid](solid/README.md).")),
            (
                "solid/README.md",
                format!(
                    "{}{}",
                    "x".repeat(MOST_BYTES_A_PAGE_MAY_HOLD),
                    " and one byte more"
                ),
            ),
        ],
    );

    let problems = problems_in(&fixture.agents());

    assert_eq!(problems.len(), 1, "expected one problem, got {problems:?}");
    assert!(
        problems[0].contains("solid/README.md")
            && problems[0].contains(&(MOST_BYTES_A_PAGE_MAY_HOLD + 18).to_string()),
        "the report must name the page and its size: {problems:?}"
    );
}

#[test]
fn a_page_exactly_at_the_size_an_agent_reads_at_once_is_let_through() {
    let link = "[the solid](solid/README.md) ";
    let fixture = Fixture::holding(
        "at_the_bound",
        &[
            (
                "README.md",
                format!(
                    "{link}{}",
                    "x".repeat(MOST_BYTES_A_PAGE_MAY_HOLD - link.len())
                ),
            ),
            ("solid/README.md", page("Nothing below.")),
        ],
    );

    let problems = problems_in(&fixture.agents());

    assert!(
        problems.is_empty(),
        "a page at the bound reported {problems:?}"
    );
}

#[test]
fn a_tree_with_no_index_is_reported() {
    let fixture = Fixture::holding("no_index", &[("solid/README.md", page("Nothing."))]);

    let problems = problems_in(&fixture.agents());

    assert!(
        problems.iter().any(|problem| problem.contains("README.md")),
        "a tree with no index must say so: {problems:?}"
    );
}

#[test]
fn the_agents_docs_tree_has_no_dead_link_no_orphan_and_no_page_too_long() {
    let problems = problems_in(&workspace_root().join("docs/agents"));

    assert!(
        problems.is_empty(),
        "docs/agents is not a tree an agent can walk:\n{}",
        problems.join("\n")
    );
}

#[test]
fn every_crate_has_an_index_page_linked_from_the_agents_index() {
    let root = workspace_root();
    let agents = root.join("docs/agents");
    let index = agents.join("README.md");
    let index_text = fs::read_to_string(&index).unwrap_or_default();
    let linked: BTreeSet<PathBuf> = link_targets(&index_text)
        .iter()
        .filter(|target| is_a_file_link(target))
        .filter_map(|target| file_a_link_leads_to(&index, target))
        .collect();

    let mut crates: Vec<String> = fs::read_dir(root.join("crates"))
        .expect("the crates folder")
        .flatten()
        .filter(|entry| entry.path().is_dir())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    crates.sort();
    assert!(!crates.is_empty(), "no crate found under crates/");

    let mut problems = Vec::new();
    for name in &crates {
        let crate_page = agents.join(name).join("README.md");
        match fs::canonicalize(&crate_page) {
            Err(_) => problems.push(format!("docs/agents/{name}/README.md does not exist")),
            Ok(found) if !linked.contains(&found) => problems.push(format!(
                "docs/agents/{name}/README.md exists but docs/agents/README.md does not link to it"
            )),
            Ok(_) => {}
        }
    }

    assert!(
        problems.is_empty(),
        "each crate needs its index page under docs/agents, linked from the index:\n{}",
        problems.join("\n")
    );
}

#[test]
fn claude_md_points_at_the_agents_index() {
    let claude = fs::read_to_string(workspace_root().join("CLAUDE.md")).expect("CLAUDE.md");

    assert!(
        claude.contains("docs/agents/README.md"),
        "CLAUDE.md must send an agent to docs/agents/README.md for where to read"
    );
}
