//! The tree an agent walks in `docs/agents/`: an index, a page per crate, a
//! page per subject. This file keeps the tree honest: a link that leads
//! nowhere, a page nobody reaches and a page too long to read at once each fail
//! a test, the way a dead path in `docs/code-map.md` would have silently
//! misled an agent.
//!
//! Closes #1230.
//! - `docs/agents/README.md` is the index; each crate has its index page under
//!   it, even if its subjects are empty yet —
//!   `every_crate_has_an_index_page_linked_from_the_agents_index`; a missing
//!   crate page and one that is not linked are told apart —
//!   `a_crate_page_that_does_not_exist_and_one_that_is_not_linked_are_told_apart`
//! - a dead link fails — `a_link_to_a_file_that_does_not_exist_is_reported`;
//!   a link in the wrong letter case is dead on every filesystem, not only on
//!   a case-sensitive one — `a_link_whose_letter_case_differs_from_the_file_name_is_reported`;
//!   a link example inside a code fence or a code span is not a link —
//!   `a_link_example_inside_a_code_fence_or_a_code_span_is_not_a_dead_link`
//! - a page unreachable from the index fails —
//!   `a_page_no_link_leads_to_is_reported`; a link inside a code fence or a
//!   code span does not reach it —
//!   `a_page_linked_only_from_inside_a_code_fence_is_unreachable`
//! - a page of the tree over a stated size fails —
//!   `a_page_one_byte_over_the_size_an_agent_reads_at_once_is_reported`, with
//!   its boundary in `a_page_exactly_at_the_size_an_agent_reads_at_once_is_let_through`
//! - the tree as it stands passes every check above —
//!   `the_agents_docs_tree_has_no_dead_link_no_orphan_and_no_page_too_long`
//! - `language.rs` passes on the new names; file names are English and
//!   snake_case — no test: `language.rs` holds that no name is French, and
//!   snake_case is kept by hand, because nothing enforces it on documents
//! - `AGENTS.md` points at `docs/agents/README.md` for where to
//!   read — `agents_md_points_at_the_agents_index`; `CLAUDE.md` imports `AGENTS.md`
//!   and holds no such line of its own
//!
//! Closes #1227.
//! - Every procedure the skills carry is a page under `docs/agents/procedures/`
//!   — no test: a page that no link leads to fails
//!   `the_agents_docs_tree_has_no_dead_link_no_orphan_and_no_page_too_long`, but
//!   that every procedure was moved is read in the diff, against the skills and
//!   agents as they stood
//! - `.claude/skills/*` and `.claude/agents/*` hold their frontmatter and a
//!   pointer, and no procedure text — no test: prose, read in the diff
//! - One page maps the three levels to models, per tool — no test: prose, in
//!   `docs/agents/procedures/levels.md`
//! - The pages say how a tool with no subagents follows `resolve-issue`: one
//!   agent, the same order, the same checks — no test: prose, in
//!   `docs/agents/procedures/without_subagents.md`
//! - The link test of #1230 passes on those pages —
//!   `the_agents_docs_tree_has_no_dead_link_no_orphan_and_no_page_too_long`
//!
//! Closes #1228.
//! - A list, in the pull request, of each memory entry read, and where it went
//!   or why it stayed — no test: the list is the body of the pull request, which
//!   no file of the repository carries
//! - Every entry that is a rule or a fact about the repository is in the
//!   repository, once, with the date and the number of the issue that taught it
//!   — no test: prose, read in the diff against the memory; the pages it adds
//!   to the tree are held by
//!   `the_agents_docs_tree_has_no_dead_link_no_orphan_and_no_page_too_long`
//! - Nothing is copied word for word from a memory file that names a person's
//!   private context — no test: prose, read in the diff against the memory
//!
//! A link is the markdown inline form `[text](target)`. A target with a scheme
//! (`https:`, `mailto:`) or made of an anchor alone is not a file and is left
//! alone; a `#fragment` after a path is cut off before the file is looked for;
//! a relative target is resolved from the folder of the page that holds it. A
//! link may leave the tree, `../../code-map.md` for instance, provided it
//! lands on a file that exists. A page that cannot be read, or an index that
//! cannot, is a problem and never an empty page.
//!
//! Closes #1231.
//! - no fact of the old page is lost: each section is found in one page of the
//!   tree — no test: a test cannot hold what an old page said, so a
//!   word-for-word comparison of the old page against the tree is made once,
//!   and its result is written in the pull request
//! - no page of the tree has a line over about 500 characters —
//!   `a_line_one_character_over_the_bound_is_reported_with_its_page_line_and_length`,
//!   with its boundary in `a_line_exactly_at_the_bound_is_let_through`; the
//!   length is in characters, not bytes —
//!   `a_line_is_counted_in_characters_and_not_in_bytes`; a table row and a code
//!   fence are lines like any other —
//!   `a_long_line_in_a_table_row_is_reported` and
//!   `a_long_line_in_a_code_fence_is_reported`; one long line is one problem —
//!   `one_long_line_in_an_otherwise_fine_page_is_exactly_one_problem`
//! - the `code-map` skill sends an agent to the crate's page and no longer to
//!   `docs/code-map.md` as a whole — no test: a skill is prose, read by the
//!   Criteria step against the diff
//! - the link test of #1230 passes —
//!   `the_agents_docs_tree_has_no_dead_link_no_orphan_and_no_page_too_long`

use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::fs;
use std::path::{Component, Path, PathBuf};

/// About four thousand tokens: what an agent reads in one call without paging.
/// A page past it can only be read by parts or searched with a grep, which is
/// how an agent ends up missing what a whole-page read would have shown.
const MOST_BYTES_A_PAGE_MAY_HOLD: usize = 16 * 1024;

/// A `grep -n` or a read prints a whole line wherever it lands, so a page cut
/// into small enough pages is still unreadable if one of its lines is not. The
/// old code map had table rows of up to 19,500 characters, and each time one was
/// hit it cost thousands of tokens for one fact. Five hundred characters is about
/// a long sentence: what a line holds when it was written to be read.
const MOST_CHARACTERS_A_LINE_MAY_HOLD: usize = 500;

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

fn without_code_spans(line: &str) -> String {
    let mut kept = String::new();
    let mut rest = line;
    while let Some(start) = rest.find('`') {
        kept.push_str(&rest[..start]);
        let after = &rest[start..];
        let ticks = after.chars().take_while(|&c| c == '`').count();
        let opening = &after[..ticks];
        let body = &after[ticks..];
        let mut search_from = 0;
        let mut closing = None;
        while let Some(found) = body[search_from..].find('`') {
            let at = search_from + found;
            let run = body[at..].chars().take_while(|&c| c == '`').count();
            if run == ticks {
                closing = Some(at + run);
                break;
            }
            search_from = at + run;
        }
        match closing {
            Some(end) => {
                kept.push(' ');
                rest = &body[end..];
            }
            None => {
                kept.push_str(opening);
                rest = body;
            }
        }
    }
    kept.push_str(rest);
    kept
}

fn text_outside_code(text: &str) -> String {
    let mut kept = String::new();
    let mut fence: Option<char> = None;
    for line in text.lines() {
        let trimmed = line.trim_start();
        let marker = ['`', '~']
            .into_iter()
            .find(|&marker| trimmed.starts_with(&marker.to_string().repeat(3)));
        match (fence, marker) {
            (None, Some(marker)) => fence = Some(marker),
            (Some(open), Some(marker)) if open == marker => fence = None,
            (Some(_), _) => {}
            (None, None) => {
                kept.push_str(&without_code_spans(line));
                kept.push('\n');
            }
        }
    }
    kept
}

fn link_targets(text: &str) -> Vec<String> {
    let text = text_outside_code(text);
    let mut targets = Vec::new();
    let mut rest = text.as_str();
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

fn folder_holds_exactly(folder: &Path, name: &OsStr) -> bool {
    fs::read_dir(folder)
        .is_ok_and(|entries| entries.flatten().any(|entry| entry.file_name() == name))
}

/// Each name in the link is checked against the directory listing, so a link in
/// the wrong letter case is dead here as it is on a case-sensitive disk.
fn file_a_link_leads_to(page: &Path, target: &str) -> Option<PathBuf> {
    let path_part = target.split('#').next().unwrap_or("");
    let mut walked = page.parent()?.to_path_buf();
    for component in Path::new(path_part).components() {
        match component {
            Component::Normal(name) => {
                if !folder_holds_exactly(&walked, name) {
                    return None;
                }
                walked.push(name);
            }
            Component::ParentDir => walked.push(".."),
            Component::CurDir => {}
            Component::RootDir | Component::Prefix(_) => return None,
        }
    }
    fs::canonicalize(walked)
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
        let text = match fs::read_to_string(&page) {
            Ok(text) => text,
            Err(error) => {
                problems.push(format!(
                    "{} cannot be read: {error}",
                    relative_name(&root, &page)
                ));
                continue;
            }
        };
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
        match fs::metadata(page) {
            Ok(meta) if meta.len() as usize > MOST_BYTES_A_PAGE_MAY_HOLD => {
                problems.push(format!(
                    "{} holds {} bytes, over the {MOST_BYTES_A_PAGE_MAY_HOLD} a page may hold",
                    relative_name(&root, page),
                    meta.len()
                ));
            }
            Ok(_) => {}
            Err(error) => problems.push(format!(
                "{} has no size to check: {error}",
                relative_name(&root, page)
            )),
        }
        if let Ok(text) = fs::read_to_string(page) {
            for (number, line) in text.lines().enumerate() {
                let length = line.chars().count();
                if length > MOST_CHARACTERS_A_LINE_MAY_HOLD {
                    problems.push(format!(
                        "{} line {} holds {length} characters, over the {MOST_CHARACTERS_A_LINE_MAY_HOLD} a line may hold",
                        relative_name(&root, page),
                        number + 1
                    ));
                }
            }
        }
    }
    problems
}

struct Fixture {
    root: PathBuf,
}

impl Fixture {
    fn holding(name: &str, files: &[(&str, &str)]) -> Fixture {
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

    fn agents(&self) -> PathBuf {
        self.root.join("agents")
    }

    fn write_bytes(&self, path: &str, bytes: &[u8]) {
        let file = self.agents().join(path);
        fs::create_dir_all(file.parent().expect("a file sits in a folder"))
            .expect("create the fixture folder");
        fs::write(&file, bytes).expect("write the fixture bytes");
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

#[test]
fn a_tree_whose_links_all_lead_somewhere_and_whose_pages_are_all_reached_has_no_problem() {
    let fixture = Fixture::holding(
        "clean",
        &[
            (
                "README.md",
                "Read [`the solid`](solid/README.md) or [the web](https://example.org/x) or [up](#top) or [mail](mailto:a@b.c).",
            ),
            (
                "solid/README.md",
                "Back to [the index](../README.md#top), then [faces](faces.md \"title\").",
            ),
            ("solid/faces.md", "See [the map](../../outside.md)."),
            ("../outside.md", "A page outside the tree."),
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
            ("README.md", "Read [the solid](solid/README.md)."),
            ("solid/README.md", "See [the faces](faces.md)."),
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
            ("README.md", "Read [the solid](solid/README.md)."),
            ("solid/README.md", "Nothing below."),
            ("solid/forgotten.md", "Nobody links here."),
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
            ("README.md", "Nothing."),
            ("a.md", "See [b](b.md)."),
            ("b.md", "See [a](a.md)."),
        ],
    );

    let problems = problems_in(&fixture.agents());

    assert_eq!(problems.len(), 2, "expected two problems, got {problems:?}");
}

fn short_lines_of(bytes: usize) -> String {
    let mut text = String::new();
    while text.len() + 100 <= bytes {
        text.push_str(&"x".repeat(99));
        text.push('\n');
    }
    text.push_str(&"x".repeat(bytes - text.len()));
    text
}

#[test]
fn a_page_one_byte_over_the_size_an_agent_reads_at_once_is_reported() {
    let over = short_lines_of(MOST_BYTES_A_PAGE_MAY_HOLD + 1);
    assert_eq!(over.len(), MOST_BYTES_A_PAGE_MAY_HOLD + 1);
    let fixture = Fixture::holding(
        "too_long",
        &[
            ("README.md", "Read [the solid](solid/README.md)."),
            ("solid/README.md", &over),
        ],
    );

    let problems = problems_in(&fixture.agents());

    assert_eq!(problems.len(), 1, "expected one problem, got {problems:?}");
    assert!(
        problems[0].contains("solid/README.md")
            && problems[0].contains(&(MOST_BYTES_A_PAGE_MAY_HOLD + 1).to_string()),
        "the report must name the page and its size: {problems:?}"
    );
}

#[test]
fn a_page_exactly_at_the_size_an_agent_reads_at_once_is_let_through() {
    let link = "[the solid](solid/README.md)\n";
    let at_the_bound = format!(
        "{link}{}",
        short_lines_of(MOST_BYTES_A_PAGE_MAY_HOLD - link.len())
    );
    assert_eq!(at_the_bound.len(), MOST_BYTES_A_PAGE_MAY_HOLD);
    let fixture = Fixture::holding(
        "at_the_bound",
        &[
            ("README.md", &at_the_bound),
            ("solid/README.md", "Nothing below."),
        ],
    );

    let problems = problems_in(&fixture.agents());

    assert!(
        problems.is_empty(),
        "a page at the bound reported {problems:?}"
    );
}

fn tree_with_a_crate_page_holding(name: &str, page: &str) -> Fixture {
    Fixture::holding(
        name,
        &[
            ("README.md", "Read [the solid](solid/README.md)."),
            ("solid/README.md", page),
        ],
    )
}

#[test]
fn a_line_one_character_over_the_bound_is_reported_with_its_page_line_and_length() {
    let long = "x".repeat(MOST_CHARACTERS_A_LINE_MAY_HOLD + 1);
    let fixture = tree_with_a_crate_page_holding("long_line", &format!("Intro.\n\n{long}\n"));

    let problems = problems_in(&fixture.agents());

    assert_eq!(problems.len(), 1, "expected one problem, got {problems:?}");
    assert!(
        problems[0].contains("solid/README.md")
            && problems[0].contains("line 3")
            && problems[0].contains(&(MOST_CHARACTERS_A_LINE_MAY_HOLD + 1).to_string())
            && problems[0].contains(&MOST_CHARACTERS_A_LINE_MAY_HOLD.to_string()),
        "the report must name the page, the line number, its length and the bound: {problems:?}"
    );
}

#[test]
fn a_line_exactly_at_the_bound_is_let_through() {
    let at_the_bound = "x".repeat(MOST_CHARACTERS_A_LINE_MAY_HOLD);
    let fixture = tree_with_a_crate_page_holding("line_at_the_bound", &at_the_bound);

    let problems = problems_in(&fixture.agents());

    assert!(
        problems.is_empty(),
        "a line at the bound reported {problems:?}"
    );
}

#[test]
fn a_line_is_counted_in_characters_and_not_in_bytes() {
    for character in ["é", "—"] {
        let wide = character.repeat(MOST_CHARACTERS_A_LINE_MAY_HOLD);
        assert!(wide.len() > MOST_CHARACTERS_A_LINE_MAY_HOLD);
        let fixture = tree_with_a_crate_page_holding("multibyte_line", &wide);

        let problems = problems_in(&fixture.agents());

        assert!(
            problems.is_empty(),
            "{} characters of {character} are within the bound, yet {problems:?}",
            MOST_CHARACTERS_A_LINE_MAY_HOLD
        );
    }
}

#[test]
fn a_long_line_in_a_table_row_is_reported() {
    let row = format!(
        "| name | what it does |\n| --- | --- |\n| `a` | {} |\n",
        "word ".repeat(MOST_CHARACTERS_A_LINE_MAY_HOLD / 4)
    );
    let fixture = tree_with_a_crate_page_holding("long_table_row", &row);

    let problems = problems_in(&fixture.agents());

    assert_eq!(problems.len(), 1, "expected one problem, got {problems:?}");
    assert!(
        problems[0].contains("solid/README.md") && problems[0].contains("line 3"),
        "the report must name the page and the row: {problems:?}"
    );
}

#[test]
fn a_long_line_in_a_code_fence_is_reported() {
    let fenced = format!(
        "Example:\n\n```\n{}\n```\n",
        "y".repeat(MOST_CHARACTERS_A_LINE_MAY_HOLD + 1)
    );
    let fixture = tree_with_a_crate_page_holding("long_fenced_line", &fenced);

    let problems = problems_in(&fixture.agents());

    assert_eq!(problems.len(), 1, "expected one problem, got {problems:?}");
    assert!(
        problems[0].contains("solid/README.md") && problems[0].contains("line 4"),
        "the report must name the page and the line in the fence: {problems:?}"
    );
}

#[test]
fn one_long_line_in_an_otherwise_fine_page_is_exactly_one_problem() {
    let page = format!(
        "# Solid\n\nShort.\n\n{}\n\nAlso short.\n",
        "z".repeat(MOST_CHARACTERS_A_LINE_MAY_HOLD + 1)
    );
    let fixture = tree_with_a_crate_page_holding("one_long_line", &page);

    let problems = problems_in(&fixture.agents());

    assert_eq!(problems.len(), 1, "expected one problem, got {problems:?}");
}

#[test]
fn a_link_example_inside_a_code_fence_or_a_code_span_is_not_a_dead_link() {
    let fixture = Fixture::holding(
        "examples_are_not_links",
        &[(
            "README.md",
            "Write a link like this:\n\n```\n[a](missing.md)\n```\n\n~~~\n[b](gone.md)\n~~~\n\nOr `[c](nowhere.md)` inline, or ``[d](`void.md)`` with two ticks.\n",
        )],
    );

    let problems = problems_in(&fixture.agents());

    assert!(
        problems.is_empty(),
        "an example is not a link, yet {problems:?}"
    );
}

#[test]
fn a_page_linked_only_from_inside_a_code_fence_is_unreachable() {
    let fixture = Fixture::holding(
        "linked_from_a_fence",
        &[
            ("README.md", "Example:\n\n```\n[a](a.md)\n```\n"),
            ("a.md", "Nothing."),
        ],
    );

    let problems = problems_in(&fixture.agents());

    assert_eq!(problems.len(), 1, "expected one problem, got {problems:?}");
    assert!(
        problems[0].contains("a.md") && problems[0].contains("not reached"),
        "the report must name the unreached page: {problems:?}"
    );
}

#[test]
fn a_page_linked_only_from_inside_a_code_span_is_unreachable() {
    let fixture = Fixture::holding(
        "linked_from_a_span",
        &[("README.md", "Example: `[a](a.md)`."), ("a.md", "Nothing.")],
    );

    let problems = problems_in(&fixture.agents());

    assert_eq!(problems.len(), 1, "expected one problem, got {problems:?}");
    assert!(
        problems[0].contains("a.md") && problems[0].contains("not reached"),
        "the report must name the unreached page: {problems:?}"
    );
}

#[test]
fn a_link_whose_letter_case_differs_from_the_file_name_is_reported() {
    let fixture = Fixture::holding(
        "wrong_case",
        &[
            ("README.md", "Read [the solid](solid/readme.md)."),
            ("solid/README.md", "Nothing below."),
        ],
    );

    let problems = problems_in(&fixture.agents());

    assert!(
        problems
            .iter()
            .any(|problem| problem.contains("solid/readme.md") && problem.contains("not a file")),
        "a link in the wrong case must be a dead link on every filesystem: {problems:?}"
    );
}

#[test]
fn a_folder_in_the_wrong_case_inside_a_link_is_reported() {
    let fixture = Fixture::holding(
        "wrong_folder_case",
        &[
            ("README.md", "Read [the solid](Solid/README.md)."),
            ("solid/README.md", "Nothing below."),
        ],
    );

    let problems = problems_in(&fixture.agents());

    assert!(
        problems
            .iter()
            .any(|problem| problem.contains("Solid/README.md") && problem.contains("not a file")),
        "a folder in the wrong case must be a dead link on every filesystem: {problems:?}"
    );
}

#[test]
fn a_page_that_cannot_be_read_is_reported() {
    let fixture = Fixture::holding("unreadable_page", &[("README.md", "Read [b](b.md).")]);
    fixture.write_bytes("b.md", &[0xff, 0xfe, 0xfd]);

    let problems = problems_in(&fixture.agents());

    assert_eq!(problems.len(), 1, "expected one problem, got {problems:?}");
    assert!(
        problems[0].contains("b.md") && problems[0].contains("cannot be read"),
        "the report must name the page and say it cannot be read: {problems:?}"
    );
}

#[test]
fn an_index_that_cannot_be_read_is_reported() {
    let fixture = Fixture::holding("unreadable_index", &[]);
    fixture.write_bytes("README.md", &[0xff, 0xfe, 0xfd]);

    let problems = problems_in(&fixture.agents());

    assert!(
        problems
            .iter()
            .any(|problem| problem.contains("README.md") && problem.contains("cannot be read")),
        "an index that cannot be read must be a problem: {problems:?}"
    );
}

#[test]
fn a_tree_with_no_index_is_reported() {
    let fixture = Fixture::holding("no_index", &[("solid/README.md", "Nothing.")]);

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
fn a_crate_page_that_does_not_exist_and_one_that_is_not_linked_are_told_apart() {
    let fixture = Fixture::holding(
        "crate_pages",
        &[
            ("README.md", "Read [the solid](solid/README.md)."),
            ("solid/README.md", "Nothing below."),
            ("sketch/README.md", "Nobody links here."),
        ],
    );

    let problems = crate_page_problems(
        &fixture.agents(),
        &["solid".into(), "sketch".into(), "part".into()],
    );

    assert_eq!(problems.len(), 2, "expected two problems, got {problems:?}");
    assert!(
        problems[0].contains("sketch/README.md") && problems[0].contains("exists but"),
        "an unlinked page must say it exists: {problems:?}"
    );
    assert!(
        problems[1].contains("part/README.md")
            && problems[1].contains("does not exist")
            && !problems[1].contains("exists but"),
        "a missing page must say it does not exist: {problems:?}"
    );
}

#[test]
fn an_agents_index_that_cannot_be_read_fails_the_crate_pages_check() {
    let fixture = Fixture::holding("crate_pages_no_index", &[("solid/README.md", "Nothing.")]);
    fixture.write_bytes("README.md", &[0xff, 0xfe]);

    let problems = crate_page_problems(&fixture.agents(), &["solid".into()]);

    assert!(
        problems
            .iter()
            .any(|problem| problem.contains("README.md") && problem.contains("cannot be read")),
        "an index that cannot be read must be a problem: {problems:?}"
    );
}

fn crate_page_problems(agents: &Path, crates: &[String]) -> Vec<String> {
    let index = agents.join("README.md");
    let index_text = match fs::read_to_string(&index) {
        Ok(text) => text,
        Err(error) => return vec![format!("docs/agents/README.md cannot be read: {error}")],
    };
    let linked: BTreeSet<PathBuf> = link_targets(&index_text)
        .iter()
        .filter(|target| is_a_file_link(target))
        .filter_map(|target| file_a_link_leads_to(&index, target))
        .collect();

    let mut problems = Vec::new();
    for name in crates {
        let crate_page = agents.join(name).join("README.md");
        match fs::canonicalize(&crate_page) {
            Err(_) => problems.push(format!("docs/agents/{name}/README.md does not exist")),
            Ok(found) if !linked.contains(&found) => problems.push(format!(
                "docs/agents/{name}/README.md exists but docs/agents/README.md does not link to it"
            )),
            Ok(_) => {}
        }
    }
    problems
}

#[test]
fn every_crate_has_an_index_page_linked_from_the_agents_index() {
    let root = workspace_root();
    let mut crates: Vec<String> = fs::read_dir(root.join("crates"))
        .expect("the crates folder")
        .flatten()
        .filter(|entry| entry.path().is_dir())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    crates.sort();
    assert!(!crates.is_empty(), "no crate found under crates/");

    let problems = crate_page_problems(&root.join("docs/agents"), &crates);

    assert!(
        problems.is_empty(),
        "each crate needs its index page under docs/agents, linked from the index:\n{}",
        problems.join("\n")
    );
}

#[test]
fn agents_md_points_at_the_agents_index() {
    let agents = fs::read_to_string(workspace_root().join("AGENTS.md")).expect("AGENTS.md");

    assert!(
        agents.contains("docs/agents/README.md"),
        "AGENTS.md must send an agent to docs/agents/README.md for where to read"
    );
}
