//! The architecture rules, in a form that fails the build.
//!
//! Closes #362.
//! - no inline test module is left under a crate's src, and one added back is
//!   refused — `the_tests_of_a_module_live_in_a_file_of_their_own`
//! - a file's length says what its code weighs, and camera.rs has left the
//!   budget — `a_file_that_outgrew_its_budget_has_to_be_split`
//! - no test file is over the budget without an entry of its own, the budget
//!   reading every source, tests and code alike —
//!   `a_file_that_outgrew_its_budget_has_to_be_split`
//! - the same tests run as before — no test: it is a count, and it was taken
//!   by hand on either side of the sweep. Eight hundred and ninety-four,
//!   unchanged, which is the only thing that says no assertion moved
//!
//! Closes #385.
//! - render.rs is under budget or gone — `a_file_that_outgrew_its_budget_has_to_be_split`,
//!   which refused the commit until its entry was dropped
//! - the grid painter has a test that reads its vertices back onto the sketch
//!   plane — no test: the assertion is
//!   `every_vertex_of_the_grid_lies_in_the_sketch_plane`, colocated in
//!   `render/grid/tests.rs`, and a bullet may only name a test of its own file
//! - every file that earned a test of its own has left the list of places with
//!   no net — `the_places_with_no_net_are_the_ones_already_named`
//! - the transcription was written at the close rather than at the open, which
//!   is what `open-a-task` asks against — no test: it is a slip, recorded here
//!   rather than quietly fixed
//!
//! Closes #387.
//! - the answer stands beside the list, in `docs/code-map.md` — no test: it is
//!   prose, and an assertion on a sentence holds its wording rather than its
//!   reasoning
//! - it stands again where the rule lives, on `PLACES_ALLOWED_TO_HAVE_NO_NET`
//!   — no test: same, and the two copies say the same thing on purpose
//! - the rule itself does not move: a place still leaves the list by earning a
//!   test of its own — `a_place_said_to_carry_no_test_carries_none`
//!
//! Closes #392.
//! - a test file of any length passes the budget —
//!   `the_budget_weighs_code_and_leaves_a_test_file_alone`
//! - a production file past the budget still fails —
//!   `the_budget_weighs_code_and_leaves_a_test_file_alone`
//! - an integration test under `crates/<crate>/tests/` is not weighed either —
//!   `the_budget_weighs_code_and_leaves_a_test_file_alone`, which holds that
//!   the sweep reads `src` and nothing else
//! - `FILES_OVER_THE_LINE_BUDGET` keeps its four entries —
//!   `a_file_that_outgrew_its_budget_has_to_be_split`
//! - and refuses a fifth that is a test file —
//!   `the_list_of_files_over_the_budget_names_no_test_file`
//! - the three other sweeps over `every_source()` keep reading test files —
//!   `a_tests_file_nobody_declared_under_cfg_test_is_not_taken_for_tests`, which
//!   holds what a test file is, and the sweeps that skip one name it themselves
//!
//! Closes #499.
//! - no signature in `larissa_part` or `larissa_app` names `Mesh` or `Polygon` —
//!   `the_insides_of_the_matter_stay_in_larissa_solid`, which reads their sources
//!   and their tests alike
//! - a rule refuses them outside `larissa_solid` —
//!   `the_insides_of_the_matter_stay_in_larissa_solid`, and what counts as naming
//!   one — `naming_the_insides_of_the_matter_is_told_from_mentioning_them`
//! - the tests' copies of a `volume` helper go through `Body` — no test: a copy
//!   that did not would have to name `Mesh`, which the rule above refuses, and
//!   what `Body::volume` comes to is held beside it in `larissa_solid`
//! - every existing test passes with no assertion changed — no test: the gate
//!   runs them all, and whether an assertion moved is read in the diff
//! - the geometry cache reads what it wrote before — no test: the assertion
//!   was `a_cache_written_before_the_body_opens_on_its_matter_and_is_written_back_unchanged`,
//!   in `crates/part/src/document/geometry_cache/tests.rs`, written before the
//!   move and a bullet may only name a test of its own file; since #527 a
//!   cache of that age is replayed rather than read, held there by
//!   `a_cache_rebuilt_before_the_exact_kernel_replays_its_design`
//!
//! Closes #724.
//! - colours written as literals elsewhere go through the theme: the amber of
//!   the message, the history, the dimension labels and the cut labels; the
//!   greys of the overlays; the red error bar while it exists — no
//!   `egui::Color32` is written out in `crates/app/src` outside `ui/theme.rs`
//!   and `ui/theme/`, and the refusal names each file and line —
//!   `a_colour_of_the_shell_is_written_in_its_theme_and_nowhere_else`; what
//!   counts as writing one out, `Color32::TRANSPARENT` and a comment left
//!   aside — `writing_a_colour_out_is_told_from_naming_one`
//!
//! Closes #1147.
//! - No crate, manifest, document or test names `cao_*` — no test: it is a
//!   rename, and what a test can reach of it is the next bullet; the quoted
//!   history of the old names, the wgpu labels and the temporary-folder
//!   prefixes are not crates and stay, which a grep cannot tell apart
//! - `cargo test --workspace` is green and the architecture test lists the new
//!   names — `a_crate_only_reaches_for_the_crates_the_graph_allows`
//!
//! Closes #579.
//! - No code path builds a body on the flats. The architecture test refuses
//!   `Mesh` and the BSP coming back — `the_flats_are_gone_and_no_crate_builds_a_body_on_them`,
//!   which reads every crate, its tests and `larissa_solid` included, for the
//!   words of `THE_FLATS` and for the modules of `MODULES_OF_THE_FLATS`; what
//!   counts as naming one — `naming_the_flats_is_told_from_mentioning_them`,
//!   and as declaring one — `declaring_a_module_of_the_flats_is_told_from_mentioning_one`
//!
//! Closes #1254.
//! - A file of 395 lines of code and 30 lines of `//!` passes —
//!   `a_file_of_395_lines_of_code_and_30_of_module_documentation_passes`
//! - a file of 405 lines of code fails, whatever its `//!` —
//!   `a_file_of_405_lines_of_code_fails_whatever_its_module_documentation`
//! - only a line starting with `//!` after trimming is left out of the count,
//!   not `///`, `//` or a blank line —
//!   `a_doc_comment_a_comment_and_a_blank_line_still_weigh`, and the trimming —
//!   `an_indented_module_documentation_line_is_not_weighed`
//! - `AGENTS.md`, `docs/code-layout.md` and the `review-rust` procedure say that
//!   the budget does not count module documentation — no test: it is prose, held
//!   by `language.rs` and by nothing that asserts
//! - `FILES_OVER_THE_LINE_BUDGET` is unchanged, or each figure that changes is
//!   explained — no test: `a_file_that_outgrew_its_budget_has_to_be_split`
//!   already holds every figure, and fails on the first that drifts
//!
//! Closes #1187.
//! - from What must not break: network only in an adapter behind a port, as
//!   the disk is; `cao_part` and the domains take none —
//!   `only_an_adapter_of_the_shell_reaches_the_network`, which reads every
//!   crate's sources for `REACHES_THE_NETWORK` outside
//!   `crates/app/src/adapters/`, and every manifest but `larissa_app`'s for the
//!   crates among them; what counts as naming one —
//!   `reaching_the_network_is_told_from_mentioning_it`
//! - found in review: no test reaches the network — the shell built by
//!   `CaoApp::new` asks nothing until it is handed releases, and the releases
//!   that ask GitHub are named in `crates/app/src/main.rs` and in their own
//!   module alone, every crate's tests read too —
//!   `only_the_real_launch_names_the_releases_that_reach_github`
//!
//! The rules themselves live in `docs/agents/procedures/architecture_graph.md`
//! and the four pages beside it. Prose holds
//! until someone moves something; this is the part that keeps holding after.
//!
//! It lives under `larissa_app` because that crate sits above every other one and
//! is the only place the whole graph is visible. It reads sources as text and
//! links against nothing, so a crate with no library target hosts it fine.
//!
//! Several of the rules are ratchets: the debt they describe already exists, so
//! they record exactly how much of it there is and refuse any more. The figures
//! are meant to fall to zero and the entries to disappear. Raising one to make
//! a test pass is the one move that empties this file of meaning.
//!
//! Some of the rules below describe folders nobody has created yet — `ui/`,
//! `ports/`, `adapters/`, `services/`. They pass over an empty set today and
//! bite the moment the first such file lands, which is the point: the rule is
//! already there when the work starts, rather than written afterwards against
//! code that has already chosen otherwise. `docs/code-layout.md` says what each
//! folder is for.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

const CRATE_DIRECTORIES: [&str; 8] = [
    "sketch", "solid", "render", "part", "prefs", "migrate", "mcp", "app",
];

/// The heading in `docs/code-map.md` under which the uncovered places are
/// listed, one per bullet, each named by a path from the workspace root.
const NO_NET_HEADING: &str = "## What has no net";

/// Every place `docs/code-map.md` is allowed to list under [`NO_NET_HEADING`].
/// The list may only shrink: an entry added here is a place that went into the
/// repository with no test, which is the one move that empties the rule of
/// meaning.
///
/// A place leaves it by earning a test of its own, never by being walked
/// through from above. #387 weighed counting the headless driver's runs and
/// refused: no text proves which files a run touched, so the link would be
/// asserted by hand, and a ratchet asserted by hand drifts. The list is not a
/// coverage report — it says a change here is caught by nothing local, which a
/// test driving the whole application from outside does not make false.
/// `docs/code-map.md` carries the argument beside the list.
const PLACES_ALLOWED_TO_HAVE_NO_NET: [&str; 20] = [
    "crates/app/src/screens/annotations.rs",
    "crates/app/src/screens/extrusion/view.rs",
    "crates/app/src/screens/mod.rs",
    "crates/app/src/screens/settings/appearance.rs",
    "crates/app/src/screens/settings/header.rs",
    "crates/app/src/screens/settings/mod.rs",
    "crates/app/src/screens/settings/navigation.rs",
    "crates/app/src/screens/settings/profiles.rs",
    "crates/app/src/screens/settings/shortcuts.rs",
    "crates/app/src/screens/settings/sketching.rs",
    "crates/app/src/screens/settings/toolbar/mod.rs",
    "crates/app/src/screens/settings/toolbar/view.rs",
    "crates/app/src/screens/settings/viewport.rs",
    "crates/app/src/screens/start_menu.rs",
    "crates/app/src/screens/viewport/input/mod.rs",
    "crates/app/src/screens/viewport/input/resizing.rs",
    "crates/app/src/screens/viewport/input/symmetric_line.rs",
    "crates/app/src/screens/viewport/navigation.rs",
    "crates/app/src/screens/viewport/view.rs",
    "crates/sketch/src/solver.rs",
];

/// The graph as it is, not a list of permissions. The test compares this with
/// the `larissa_*` dependencies every manifest actually declares, so an edge named
/// here that no `Cargo.toml` carries fails just as surely as one nobody allowed.
/// An entry is added in the same commit as the dependency it describes.
const ALLOWED_EDGES: [(&str, &[&str]); 8] = [
    ("sketch", &[]),
    ("solid", &[]),
    ("render", &[]),
    ("part", &["larissa_sketch", "larissa_solid"]),
    ("prefs", &[]),
    ("migrate", &[]),
    ("mcp", &["larissa_part", "larissa_sketch", "larissa_solid"]),
    (
        "app",
        &[
            "larissa_mcp",
            "larissa_part",
            "larissa_prefs",
            "larissa_render",
            "larissa_sketch",
            "larissa_solid",
        ],
    ),
];

const INTERFACE_CRATES: [&str; 4] = ["egui", "eframe", "winit", "egui-wgpu"];

/// What reaches the network: the HTTP client, the TLS under it, and the
/// standard library's sockets. An adapter of the shell names them, behind the
/// port the shell asks, and nothing else in any crate does (#1187): the disk is
/// reached the same way below the shell.
const REACHES_THE_NETWORK: [&str; 3] = ["ureq", "rustls", "std::net"];

/// The crates among them, which no manifest but `larissa_app`'s declares.
const CRATES_OF_THE_NETWORK: [&str; 2] = ["ureq", "rustls"];

/// Where the network may be reached from.
const ADAPTERS_OF_THE_SHELL: &str = "crates/app/src/adapters/";

/// The releases that ask GitHub, for real.
const THE_RELEASES_ON_GITHUB: &str = "GithubReleases";

/// Where they may be named: the launch that wires them, and their own module
/// with its tests. Every other launch, a test's among them, is handed a fake
/// or asks nothing at all.
const WHERE_THE_RELEASES_ON_GITHUB_ARE_NAMED: [&str; 2] = [
    "crates/app/src/main.rs",
    "crates/app/src/adapters/github_releases",
];

const REACHES_OUTSIDE: [&str; 6] = [
    "std::fs",
    "std::net",
    "directories::",
    "Utc::now",
    "SystemTime::now",
    "std::env::",
];

/// An equality too, despite the name: a file listed here that has stopped
/// reaching outside fails the test. It is a ratchet — the entry disappears in
/// the commit that gives the file its port, and no entry is added ahead of the
/// code that needs it.
const FILES_ALLOWED_TO_REACH_OUTSIDE: [&str; 0] = [];

/// What the matter is made of inside `larissa_solid`. Everything above it talks to
/// a `Body`, so that whatever computes the matter next — this kernel, another
/// one, the same flats with their true surfaces — can change what a body is
/// made of without the rest of the workspace noticing (#499).
///
/// The tests of the crates above it are read with their code: a test that
/// builds a `Mesh` by hand holds the kernel to the shape it has today, and is
/// the first thing a new kernel would have to break.
///
/// The exact kernel is named by its module, `brep`, rather than by its types:
/// they are called `Body`, `Face`, `Circle`, `Region`, as half the workspace's
/// are. `the_exact_kernel_stays_behind_the_body` holds the production code to
/// it already; this holds the tests too (#526).
const INSIDES_OF_THE_MATTER: [&str; 3] = ["Mesh", "Polygon", "brep"];

/// What the flats were made of and what built a body on them, gone since
/// #579: their pieces and the meshes of them, the matter they made, the ways
/// a body went to them, and the two booleans of their BSP the body called.
/// The exact kernel computes every part, and none of these comes back, in
/// any crate, `larissa_solid` and every test included.
///
/// The BSP's own types are left out on purpose: `Plane`, `Node` and `Split`
/// name half the workspace already, and `Tree` and `Half` are words a tree
/// of features or a drawing may well want. Its module is refused instead,
/// with the others, by [`MODULES_OF_THE_FLATS`].
const THE_FLATS: [&str; 9] = [
    "Mesh",
    "Polygon",
    "Flats",
    "of_flats",
    "raised_flats",
    "as_flats",
    "turned_flats",
    "union_counted",
    "difference_counted",
];

/// The files that name a word of [`THE_FLATS`] for something else, and the
/// word: the exact kernel's tessellation refines a mesh of triangles of its
/// own, private to it. An equality, so that an entry goes the day its file
/// stops naming the word, and a file the flats come back in fails.
const NAMED_LIKE_THE_FLATS: [(&str, &str); 2] = [
    (
        "crates/solid/src/brep/tessellation/outline/central/refinement.rs",
        "Mesh",
    ),
    (
        "crates/solid/src/brep/tessellation/outline/central/refinement/tests.rs",
        "Mesh",
    ),
];

/// The modules the flats were in `larissa_solid`, by the file that declared
/// each: the meshes, the BSP, the sweeps and the clipping at the crate's
/// root, and the body's matter on the flats. None is declared any more, and
/// neither its file nor its folder of tests is there. `Loop` and
/// `ray_triangle`, which the exact kernel and the tests still use, live in a
/// module of another name.
const MODULES_OF_THE_FLATS: [(&str, &str); 5] = [
    ("crates/solid/src/lib.rs", "mesh"),
    ("crates/solid/src/lib.rs", "boolean"),
    ("crates/solid/src/lib.rs", "sweep"),
    ("crates/solid/src/lib.rs", "clipping"),
    ("crates/solid/src/body.rs", "flats"),
];

/// The files outside `larissa_solid` that still name one of
/// [`INSIDES_OF_THE_MATTER`]. An equality, as [`FILES_ALLOWED_TO_REACH_OUTSIDE`]
/// is. Empty since #499 handed every one of them a `Body`, and the first file
/// to name one again fails the test.
const FILES_STILL_NAMING_THE_INSIDES_OF_THE_MATTER: [&str; 0] = [];

/// Past this, a file is holding more than one responsibility. The figure is
/// arbitrary; what is not is that every file above it can be named.
const LINE_BUDGET: usize = 400;

const FILES_OVER_THE_LINE_BUDGET: [(&str, usize); 3] = [
    ("crates/app/src/screens/viewport/input/mod.rs", 440),
    ("crates/sketch/src/sketch.rs", 570),
    ("crates/sketch/src/solver.rs", 783),
];

/// Sweeps of the whole drawing, each with the test that walks the exhaustive
/// fixture rather than a list somebody typed. The list may only grow.
///
/// `duplicate` — which the mirror and both patterns go through, so it is one
/// sweep and not three — and `erase` already `match` on `Element` with no
/// wildcard, and the compiler has been holding them all along. They carry the
/// test all the same: a sweep held by a match today is a sweep somebody
/// rewrites as a chain of `if let` tomorrow, which is what `pick` is.
///
/// Owed: the `.lpart` round trip. The fixture is `#[cfg(test)]` inside
/// `larissa_sketch`, so `larissa_part` cannot see it without a `test-support` feature,
/// and #327 is building that machinery there.
const OPERATIONS_THAT_SWEEP_THE_WHOLE_DRAWING: [(&str, &str); 4] = [
    (
        "crates/sketch/src/banding.rs",
        "a_box_over_the_whole_drawing_catches_one_of_every_kind",
    ),
    (
        "crates/sketch/src/duplicating.rs",
        "a_copy_answers_for_one_of_every_kind",
    ),
    (
        "crates/sketch/src/element.rs",
        "erasing_answers_for_one_of_every_kind",
    ),
    (
        "crates/sketch/src/picking.rs",
        "a_click_on_the_drawing_finds_one_of_every_kind",
    ),
];

const SPOKEN_TO_A_DEVELOPER: [&str; 8] = [
    "#[error(",
    ".expect(",
    "panic!(",
    "assert!(",
    "assert_eq!(",
    "assert_ne!(",
    "unreachable!(",
    "todo!(",
];

const BUCKETS_NAMED_AFTER_NOTHING: [&str; 11] = [
    "util", "utils", "helper", "helpers", "common", "misc", "shared", "manager", "handler",
    "stuff", "various",
];

/// Widgets a screen styles by hand. Layout containers — `Frame`, `Area`,
/// `ScrollArea`, the panels — are not here: arranging a screen is a screen's
/// own business. Dressing a slider for the twenty-second time is not.
const WIDGETS_A_SCREEN_SHOULD_NOT_DRESS: [&str; 11] = [
    "egui::Button::",
    "egui::Label::",
    "egui::RichText::",
    "egui::TextEdit::",
    "egui::Slider::",
    "egui::ComboBox::",
    "egui::Checkbox::",
    "egui::DragValue::",
    "egui::SelectableLabel::",
    "egui::ProgressBar::",
    "egui::Hyperlink::",
];

/// Sentences `larissa_app` still writes out instead of naming a key. #203 emptied
/// it, so the rule it was ratcheting towards now stands on its own: a file
/// added here is a sentence out of a translator's reach. A single character is
/// not counted — a glyph is drawn rather than read, which is why
/// `wording/constraints.rs` keeps its marks.
const SENTENCES_STILL_WRITTEN_OUT: [(&str, usize); 0] = [];

/// Modes under `screens/` that still decide and draw in the same place.
/// `explorer` and `ribbon` show the shape: a `state.rs` that holds what the
/// screen knows, a `view.rs` that draws it. The list may only shrink.
const MODES_WITHOUT_A_PRESENTER: [&str; 2] = ["settings", "sketch"];

const RAW_WIDGETS_LEFT_IN_THE_SCREENS: [(&str, usize); 1] =
    [("crates/app/src/screens/settings/viewport.rs", 3)];

#[test]
fn a_tests_file_nobody_declared_under_cfg_test_is_not_taken_for_tests() {
    assert!(
        is_nothing_but_tests("crates/app/src/screens/explorer/state/tests.rs"),
        "the file beside state.rs is declared under #[cfg(test)] and is tests",
    );
    assert!(
        is_nothing_but_tests("crates/part/src/document/tests.rs"),
        "the rule holds below the shell too, where the strictest of these tests runs",
    );
    assert!(!is_nothing_but_tests("crates/app/src/app.rs"));
    assert!(
        !is_nothing_but_tests("crates/app/src/screens/nothing/tests.rs"),
        "a tests.rs with no module above it ships",
    );
    assert!(!declares_tests_under_cfg("mod tests;"));
    assert!(declares_tests_under_cfg("#[cfg(test)]\nmod tests;"));
}

#[test]
fn a_crate_only_reaches_for_the_crates_the_graph_allows() {
    for (directory, allowed) in ALLOWED_EDGES {
        let declared = declared_dependencies(&manifest(directory));
        let edges: BTreeSet<&str> = declared
            .iter()
            .map(String::as_str)
            .filter(|name| name.starts_with("larissa_"))
            .collect();
        let expected: BTreeSet<&str> = allowed.iter().copied().collect();

        assert_eq!(
            edges, expected,
            "crates/{directory} no longer matches the dependency graph",
        );
    }
}

#[test]
fn a_crate_reached_only_by_the_tests_is_still_read_off_the_manifest() {
    let manifest = "\
[package]
name = \"probe\"

[dependencies]
glam = \"0.33\"

[dev-dependencies]
egui = \"0.36\"

[build-dependencies]
cc = \"1\"

[target.'cfg(windows)'.dependencies]
winit = \"0.30\"

[dependencies.serde]
version = \"1\"
features = [\"derive\"]

[[bin]]
name = \"probe\"
";

    let expected: BTreeSet<String> = ["cc", "egui", "glam", "serde", "winit"]
        .iter()
        .map(|name| name.to_string())
        .collect();

    assert_eq!(declared_dependencies(manifest), expected);
}

#[test]
fn a_crate_naming_itself_for_its_own_tests_reaches_for_nothing_new() {
    let manifest = "\
[package]
name = \"larissa_solid\"

[dependencies]
glam = \"0.33\"

[dev-dependencies]
larissa_solid = { path = \".\", features = [\"test-support\"] }
";

    let expected: BTreeSet<String> = ["glam".to_string()].into_iter().collect();

    assert_eq!(declared_dependencies(manifest), expected);
}

#[test]
fn the_two_geometry_crates_stay_alone_with_their_maths() {
    let expected: BTreeSet<String> = ["glam", "serde"]
        .iter()
        .map(|name| name.to_string())
        .collect();

    for directory in ["sketch", "solid"] {
        assert_eq!(
            declared_dependencies(&manifest(directory)),
            expected,
            "crates/{directory} is a pure domain and takes nothing but glam and serde",
        );
    }
}

#[test]
fn no_interface_crate_is_ever_pulled_in_below_the_shell() {
    for directory in [
        "sketch", "solid", "render", "part", "prefs", "migrate", "mcp",
    ] {
        let declared = declared_dependencies(&manifest(directory));
        for interface in INTERFACE_CRATES {
            assert!(
                !declared.contains(interface),
                "crates/{directory} depends on {interface}: only larissa_app may know the interface",
            );
        }
    }

    for directory in ["sketch", "solid", "part", "prefs", "migrate", "mcp"] {
        assert!(
            !declared_dependencies(&manifest(directory)).contains("wgpu"),
            "crates/{directory} depends on wgpu: the GPU stops at larissa_render",
        );
    }
}

#[test]
fn only_an_adapter_of_the_shell_reaches_the_network() {
    let reaching: Vec<String> = every_source()
        .into_iter()
        .filter(|(path, _)| !path.starts_with(ADAPTERS_OF_THE_SHELL))
        .flat_map(|(path, source)| {
            names_of_the_network(&source)
                .into_iter()
                .map(move |name| format!("{path} names {name}"))
        })
        .collect();
    assert!(
        reaching.is_empty(),
        "the network is reached outside {ADAPTERS_OF_THE_SHELL}:\n  {}\nName a port \
         instead, and let an adapter of the shell reach it.",
        reaching.join("\n  "),
    );

    for directory in CRATE_DIRECTORIES.iter().filter(|name| **name != "app") {
        let declared = declared_dependencies(&manifest(directory));
        for network in CRATES_OF_THE_NETWORK {
            assert!(
                !declared.contains(network),
                "crates/{directory} depends on {network}: only larissa_app's adapters reach \
                 the network",
            );
        }
    }
}

#[test]
fn only_the_real_launch_names_the_releases_that_reach_github() {
    let naming: Vec<String> = CRATE_DIRECTORIES
        .iter()
        .flat_map(|directory| everything_written_in(directory))
        .filter(|(path, _)| {
            !WHERE_THE_RELEASES_ON_GITHUB_ARE_NAMED
                .iter()
                .any(|allowed| path.starts_with(allowed))
        })
        .filter(|(_, source)| names_in_code(source, THE_RELEASES_ON_GITHUB))
        .map(|(path, _)| path)
        .collect();
    assert!(
        naming.is_empty(),
        "{THE_RELEASES_ON_GITHUB} asks GitHub for real, and it is named in {naming:?}: only \
         main.rs hands it to the shell, and a test hands it a fake through \
         CaoApp::with_releases",
    );
}

#[test]
fn reaching_the_network_is_told_from_mentioning_it() {
    for named in [
        "use ureq::tls::{RootCerts, TlsConfig, TlsProvider};",
        "let agent = ureq::Agent::new_with_defaults();",
        ".unversioned_rustls_crypto_provider(Arc::new(rustls::crypto::ring::default_provider()))",
        "use std::net::TcpStream;",
        "let socket = std::net::UdpSocket::bind(\"0.0.0.0:0\")?;",
    ] {
        assert!(
            !names_of_the_network(named).is_empty(),
            "{named} reaches the network and the rule let it through",
        );
    }
    for mentioned in [
        "// The adapter asks GitHub with ureq, over rustls on ring.",
        "/// The real adapter (ureq) lives in `adapters/`.",
        "let said = \"ureq could not reach std::net\";",
        "let pressureq = surequest();",
        "fn rustlsish(network: &Network) -> bool {",
        "let unversioned_rustls_crypto_provider = 1;",
    ] {
        assert!(
            names_of_the_network(mentioned).is_empty(),
            "{mentioned} reaches nothing and the rule took it for the network",
        );
    }
}

/// Which of `REACHES_THE_NETWORK` the code of a source names.
fn names_of_the_network(source: &str) -> Vec<&'static str> {
    REACHES_THE_NETWORK
        .into_iter()
        .filter(|name| names_in_code(source, name))
        .collect()
}

#[test]
fn only_the_named_files_reach_for_the_disk_the_clock_or_the_environment() {
    let allowed: BTreeSet<&str> = FILES_ALLOWED_TO_REACH_OUTSIDE.iter().copied().collect();
    let mut still_reaching: BTreeSet<&str> = BTreeSet::new();

    for (path, source) in sources_below_the_interface() {
        if path.contains("/adapters/") {
            continue;
        }
        let reaches = REACHES_OUTSIDE.iter().any(|call| source.contains(call));
        match allowed.get(path.as_str()) {
            Some(known) => {
                if reaches {
                    still_reaching.insert(known);
                }
            }
            None => assert!(
                !reaches,
                "{path} touches the disk, the clock or the environment. \
                 Take a trait instead, and let the adapter do it.",
            ),
        }
    }

    assert_eq!(
        still_reaching, allowed,
        "a file no longer reaches outside: drop it from FILES_ALLOWED_TO_REACH_OUTSIDE",
    );
}

#[test]
fn the_insides_of_the_matter_stay_in_larissa_solid() {
    let naming: BTreeSet<String> = CRATE_DIRECTORIES
        .iter()
        .filter(|name| **name != "solid")
        .flat_map(|directory| everything_written_in(directory))
        .filter(|(_, source)| {
            INSIDES_OF_THE_MATTER
                .iter()
                .any(|name| names_in_code(source, name))
        })
        .map(|(path, _)| path)
        .collect();
    let known: BTreeSet<String> = FILES_STILL_NAMING_THE_INSIDES_OF_THE_MATTER
        .iter()
        .map(|path| path.to_string())
        .collect();

    let newly: Vec<&String> = naming.difference(&known).collect();
    assert!(
        newly.is_empty(),
        "{newly:?} name what the matter is made of inside larissa_solid. \
         Talk to a Body: it is the one thing the matter shows the rest of the workspace.",
    );
    let handed_a_body: Vec<&String> = known.difference(&naming).collect();
    assert!(
        handed_a_body.is_empty(),
        "{handed_a_body:?} no longer name the insides of the matter: drop them from \
         FILES_STILL_NAMING_THE_INSIDES_OF_THE_MATTER",
    );
}

#[test]
fn naming_the_insides_of_the_matter_is_told_from_mentioning_them() {
    for named in [
        "use larissa_solid::Mesh;",
        "fn volume(mesh: &larissa_solid::Mesh) -> f64 {",
        "    polygons: faces.into_iter().filter_map(Polygon::new).collect(),",
        "let solid: Option<Mesh> = None;",
        "use larissa_solid::brep::{Body, Listing};",
        "let raised = brep::Body::raised(&outline, &[], frame, travel);",
        "fn volume(mesh: &Mesh) -> f64 {",
        "let painted_and_matter: (egui::Mesh, Mesh) = both();",
    ] {
        assert!(
            INSIDES_OF_THE_MATTER
                .iter()
                .any(|name| names_in_code(named, name)),
            "{named} names one and the rule let it through",
        );
    }
    for mentioned in [
        "// a Mesh is what the matter used to be called up here",
        "/// The `Polygon` a ray met, once.",
        "let meshes = polygons.len();",
        "const NAMES: [&str; 2] = [\"Mesh\", \"Polygon\"];",
        "struct MeshLike;",
        "fn polygonal(sides: usize) -> SubPolygon {",
        "/// What `brep` hands back, once a Body holds it.",
        "let breps = bodies.len();",
        "fn quads(mesh: &egui::Mesh) -> Vec<Vertex> {",
        "egui::Shape::Mesh(mesh) if mesh.vertices.len() > 3 => {",
        "Shape::Mesh(mesh) => painted.push(mesh),",
    ] {
        assert!(
            !INSIDES_OF_THE_MATTER
                .iter()
                .any(|name| names_in_code(mentioned, name)),
            "{mentioned} names none of them and the rule took it for one",
        );
    }
}

#[test]
fn the_flats_are_gone_and_no_crate_builds_a_body_on_them() {
    let root = workspace_root();
    let mut found: Vec<String> = Vec::new();
    for directory in CRATE_DIRECTORIES {
        for (path, source) in everything_written_in(directory) {
            for name in THE_FLATS {
                let something_else = NAMED_LIKE_THE_FLATS.contains(&(path.as_str(), name));
                if names_in_code(&source, name) && !something_else {
                    found.push(format!("{path} names {name}"));
                }
            }
        }
    }
    for (declared_in, module) in MODULES_OF_THE_FLATS {
        let source = fs::read_to_string(root.join(declared_in)).unwrap_or_default();
        if declares_a_module(&source, module) {
            found.push(format!("{declared_in} declares `mod {module}`"));
        }
        for place in where_a_module_lives(declared_in, module) {
            if root.join(&place).exists() {
                found.push(format!("{place} is still there"));
            }
        }
    }

    assert!(
        found.is_empty(),
        "the flats are gone (#579): the exact kernel computes every part, and nothing \
         builds a body on flat pieces again, nor keeps the machinery to. Found:\n{}",
        found.join("\n"),
    );
    let named_no_more: Vec<String> = NAMED_LIKE_THE_FLATS
        .iter()
        .filter(|(path, name)| {
            !names_in_code(
                &fs::read_to_string(root.join(path)).unwrap_or_default(),
                name,
            )
        })
        .map(|(path, name)| format!("{path} ({name})"))
        .collect();
    assert!(
        named_no_more.is_empty(),
        "{named_no_more:?} no longer name that word: drop them from NAMED_LIKE_THE_FLATS",
    );
}

#[test]
fn naming_the_flats_is_told_from_mentioning_them() {
    for named in [
        "use crate::mesh::{Mesh, Polygon};",
        "    Flats(Flats),",
        "            Matter::Flats(flats) => flats.mesh.volume(),",
        "        Body::of_flats(mesh, next)",
        "    fn raised_flats(mesh: Mesh) -> Body {",
        "    fn as_flats(&self) -> Cow<'_, Mesh> {",
        "        turned_flats(profile, frame, turn).map_or(0, |swept| swept.len())",
        "            _ => Ok(self.on_a_tree(other, Pieces::union_counted)),",
        "let joined = first.difference_counted(&second, floor, &mut next);",
        "    polygons: faces.into_iter().filter_map(Polygon::new).collect(),",
    ] {
        assert!(
            THE_FLATS.iter().any(|name| names_in_code(named, name)),
            "{named} names the flats and the rule let it through",
        );
    }
    for mentioned in [
        "// the flats were a Mesh of Polygon pieces, until #579",
        "/// `Body::of_flats` went with them.",
        "let flats = two_flats_about(offsets, apart, latitude.to_radians());",
        "fn are_two_turned_flats_apart(one: &Body, other: &Body) -> bool {",
        "egui::Shape::Mesh(mesh) if mesh.texture_id == egui::TextureId::default() => {",
        "fn quads(mesh: &egui::Mesh) -> Vec<&[egui::epaint::Vertex]> {",
        "let polygons = corners.chunks(3).count();",
        "polygon(&mut history, 0, &corners);",
        "const NAMES: [&str; 2] = [\"Mesh\", \"Flats\"];",
        "struct FlatsLike;",
        "let union_count = pieces.len();",
    ] {
        assert!(
            !THE_FLATS.iter().any(|name| names_in_code(mentioned, name)),
            "{mentioned} names none of the flats and the rule took it for one",
        );
    }
}

#[test]
fn declaring_a_module_of_the_flats_is_told_from_mentioning_one() {
    for declared in [
        "mod mesh;",
        "pub(crate) mod boolean;",
        "#[path = \"pieces.rs\"] mod flats;",
        "pub mod sweep {",
        "mod clipping; // the cut along a plane",
    ] {
        assert!(
            MODULES_OF_THE_FLATS
                .iter()
                .any(|(_, module)| declares_a_module(declared, module)),
            "{declared} declares a module of the flats and the rule let it through",
        );
    }
    for mentioned in [
        "// mod mesh; went with the flats",
        "mod meshes;",
        "use crate::sweep::Loop;",
        "pub use sweep::Loop;",
        "mod tessellation; // its own sweep",
        "let mode = boolean;",
        "/// The `mod sweep` of the tessellation is its own.",
    ] {
        assert!(
            !MODULES_OF_THE_FLATS
                .iter()
                .any(|(_, module)| declares_a_module(mentioned, module)),
            "{mentioned} declares no module of the flats and the rule took it for one",
        );
    }
    assert_eq!(
        where_a_module_lives("crates/solid/src/lib.rs", "sweep"),
        ["crates/solid/src/sweep.rs", "crates/solid/src/sweep"],
    );
    assert_eq!(
        where_a_module_lives("crates/solid/src/body.rs", "flats"),
        [
            "crates/solid/src/body/flats.rs",
            "crates/solid/src/body/flats"
        ],
    );
}

#[test]
fn the_exact_kernel_stays_behind_the_body() {
    let reaching: Vec<String> = ["part", "mcp", "app"]
        .iter()
        .flat_map(|directory| sources_of(directory))
        .filter(|(path, source)| !is_nothing_but_tests(path) && reaches_the_exact_kernel(source))
        .map(|(path, _)| path)
        .collect();

    assert!(
        reaching.is_empty(),
        "{reaching:?} reach for larissa_solid::brep. The exact kernel computes the matter \
         behind a Body; talk to the Body, as for the flats.",
    );
}

/// #526: the long campaigns over solids stay out of every build that does not
/// ask for them, so that work on any other issue never compiles them.
#[test]
fn the_long_campaigns_over_solids_are_compiled_only_when_asked_for() {
    const ASKED_FOR: &str = "#[cfg(feature = \"campaigns\")]";
    let compiled_anyway: Vec<String> = everything_written_in("solid")
        .into_iter()
        .filter(|(path, _)| path.starts_with("crates/solid/tests/"))
        .filter(|(_, source)| {
            let gated = source.find(ASKED_FOR).unwrap_or(source.len());
            source
                .match_indices("#[ignore = \"a campaign")
                .any(|(at, _)| at < gated)
        })
        .map(|(path, _)| path)
        .collect();

    assert!(
        compiled_anyway.is_empty(),
        "{compiled_anyway:?} hold a campaign the gate compiles: put it below {ASKED_FOR}",
    );
    assert!(
        manifest("solid").contains("campaigns = []"),
        "larissa_solid declares the feature its campaigns are compiled under",
    );
}

#[test]
fn reaching_for_the_exact_kernel_is_told_from_mentioning_it() {
    for reaching in [
        "use larissa_solid::brep;",
        "use larissa_solid::brep::{Body, Declined};",
        "let body = larissa_solid::brep::Body::raised(&outline, &[], frame, travel);",
        "use larissa_solid::{Body, brep};",
        "use larissa_solid::{\n    FaceHit,\n    brep::Declined,\n};",
        "use larissa_solid::{FaceHit, brep as exact};",
        "use larissa_solid::{profile::Frame, brep::{self, Listing}};",
    ] {
        assert!(
            reaches_the_exact_kernel(reaching),
            "{reaching} reaches for the exact kernel and the rule let it through",
        );
    }
    for mentioning in [
        "// larissa_solid::brep is what computes the matter behind the body",
        "/// Raised by `larissa_solid::brep` once the body holds it.",
        "let brep = faces.len();",
        "use larissa_solid::{Body, FaceHit};",
        "let path = \"larissa_solid::brep\";",
        "use larissa_solid::profile::{Contour, Frame};",
        "use larissa_solid::{Body, breps};",
        "pub fn raised() {}\n\n#[cfg(test)]\nmod tests;\nuse larissa_solid::brep;",
    ] {
        assert!(
            !reaches_the_exact_kernel(mentioning),
            "{mentioning} reaches for nothing and the rule took it for the exact kernel",
        );
    }
}

#[test]
fn text_meant_for_a_reader_never_sinks_below_the_interface() {
    let mut said_too_low: Vec<String> = Vec::new();

    for (path, source) in sources_below_the_interface() {
        if is_nothing_but_tests(&path) {
            continue;
        }
        for (number, literal) in reader_text_in(&source) {
            said_too_low.push(format!("{path}:{number}  \"{literal}\""));
        }
    }

    assert!(
        said_too_low.is_empty(),
        "a layer below larissa_app is choosing words a reader will see:\n  {}\n\
         Return a named case and let larissa_app say it. That is what makes \
         translation a wiring job rather than a rewrite.",
        said_too_low.join("\n  "),
    );
}

#[test]
fn a_sentence_the_interface_shows_is_named_rather_than_written_out() {
    let mut left: BTreeMap<&str, usize> = SENTENCES_STILL_WRITTEN_OUT.iter().copied().collect();

    for (path, source) in sources_of("app") {
        if is_nothing_but_tests(&path) {
            continue;
        }
        let written_out = sentences_written_out(&source);
        let allowed = left.remove(path.as_str()).unwrap_or(0);

        assert_eq!(
            written_out.len(),
            allowed,
            "{path} writes out {} sentences, {allowed} were left to it:\n  {}\n\
             A sentence the user reads belongs in crates/app/src/lang/fr.json under \
             a key the code names. Once one is moved, lower the figure here.",
            written_out.len(),
            written_out
                .iter()
                .map(|(number, literal)| format!("{path}:{number}  \"{literal}\""))
                .collect::<Vec<_>>()
                .join("\n  "),
        );
    }

    assert!(
        left.is_empty(),
        "these files are gone but are still owed sentences: {:?}",
        left.keys().collect::<Vec<_>>(),
    );
}

#[test]
fn every_name_is_snake_case_and_none_of_them_is_a_bucket() {
    let buckets: BTreeSet<&str> = BUCKETS_NAMED_AFTER_NOTHING.iter().copied().collect();

    for (path, _) in every_source() {
        let inside_src = path.split("/src/").nth(1).expect("a path under src/");

        for name in inside_src.trim_end_matches(".rs").split('/') {
            assert!(
                name.chars().all(|character| character.is_ascii_lowercase()
                    || character.is_ascii_digit()
                    || character == '_'),
                "{path}: `{name}` is not snake_case. Rust module names are identifiers, \
                 so neither kebab-case nor a dotted suffix can ever name a file here. \
                 The role is carried by the folder — see docs/code-layout.md.",
            );
            assert!(
                !buckets.contains(name),
                "{path}: `{name}` names no responsibility, so everything ends up in it. \
                 Name what is inside, or put it with the thing it serves.",
            );
        }
    }
}

/// Since #362 a module keeps its tests in a file of its own, so that a file's
/// length says what its code weighs rather than what checks it.
#[test]
fn the_tests_of_a_module_live_in_a_file_of_their_own() {
    let mut inline: Vec<String> = Vec::new();

    for (path, source) in every_source() {
        if source.contains("#[cfg(test)]\nmod tests {")
            || source.contains("#[cfg(test)]\npub(crate) mod tests {")
        {
            inline.push(path);
        }
    }

    assert!(
        inline.is_empty(),
        "these keep their tests inline: {inline:?}. A module's tests go in a \
         tests.rs of its own beside it — `#[cfg(test)] mod tests;` — so that \
         the length of the file says what its code weighs.",
    );
}

#[test]
fn a_file_that_outgrew_its_budget_has_to_be_split() {
    let budgets: BTreeMap<&str, usize> = FILES_OVER_THE_LINE_BUDGET.iter().copied().collect();
    let mut seen: BTreeSet<&str> = BTreeSet::new();

    for (path, source) in every_source() {
        if let Some((known, _)) = budgets.get_key_value(path.as_str()) {
            seen.insert(known);
        }
        if let Some(complaint) = what_the_budget_says(&path, lines_that_weigh(&source), &budgets) {
            panic!("{complaint}");
        }
    }

    let listed: BTreeSet<&str> = budgets.keys().copied().collect();
    assert_eq!(seen, listed, "these files are gone but still hold a budget",);
}

#[test]
fn the_budget_weighs_code_and_leaves_a_test_file_alone() {
    let nothing_listed = BTreeMap::new();
    let far_past = LINE_BUDGET + 100;

    assert!(
        what_the_budget_says("crates/app/src/app.rs", far_past, &nothing_listed).is_some(),
        "a production file past the budget still fails",
    );
    assert!(
        what_the_budget_says(
            "crates/part/src/document/tests.rs",
            far_past,
            &nothing_listed
        )
        .is_none(),
        "a tests.rs holds one responsibility, which is checking the module beside it",
    );
    assert!(
        what_the_budget_says(
            "crates/sketch/src/sketch/tests/rules.rs",
            far_past,
            &nothing_listed,
        )
        .is_none(),
        "so does a file the tests of a module are carved into by subject",
    );
    assert!(
        every_source()
            .iter()
            .all(|(path, _)| path.contains("/src/")),
        "the sweep reads src only, so an integration test under crates/<crate>/tests/ \
         is not weighed either",
    );
}

#[test]
fn a_file_of_395_lines_of_code_and_30_of_module_documentation_passes() {
    let source = format!(
        "{}{}",
        "//! a line of the module\n".repeat(30),
        "code\n".repeat(395)
    );
    let path = "crates/app/src/app.rs";

    assert_eq!(
        source.lines().count(),
        425,
        "the fixture is 425 lines on disk"
    );
    assert_eq!(
        what_the_budget_says(path, lines_that_weigh(&source), &BTreeMap::new()),
        None,
        "395 lines of code weigh under {LINE_BUDGET}, however much the module says of itself",
    );
}

#[test]
fn a_file_of_405_lines_of_code_fails_whatever_its_module_documentation() {
    let path = "crates/app/src/app.rs";
    let bare = "code\n".repeat(405);
    let documented = format!("{}{}", "//! a line of the module\n".repeat(30), bare);

    for (source, what) in [(bare, "no `//!`"), (documented, "30 lines of `//!`")] {
        assert!(
            what_the_budget_says(path, lines_that_weigh(&source), &BTreeMap::new()).is_some(),
            "405 lines of code are past {LINE_BUDGET} with {what}",
        );
    }
}

#[test]
fn a_doc_comment_a_comment_and_a_blank_line_still_weigh() {
    let source = "/// an item\n// a thought\n\ncode\n";

    assert_eq!(
        lines_that_weigh(source),
        4,
        "only `//!` is left out: `///`, `//` and a blank line are the code's weight",
    );
}

#[test]
fn an_indented_module_documentation_line_is_not_weighed() {
    let source = "    //! indented\n\t//! tabbed\n//! flush\ncode\n";

    assert_eq!(
        lines_that_weigh(source),
        1,
        "a `//!` line is module documentation once trimmed, whatever its indentation",
    );
}

#[test]
fn the_list_of_files_over_the_budget_names_no_test_file() {
    let tests: Vec<&str> = FILES_OVER_THE_LINE_BUDGET
        .iter()
        .map(|(path, _)| *path)
        .filter(|path| is_nothing_but_tests(path))
        .collect();

    assert!(
        tests.is_empty(),
        "these are test files, and the budget does not weigh one: {tests:?}. \
         An entry here undoes that exemption from the other end.",
    );
}

#[test]
fn a_screen_reaches_for_a_primitive_rather_than_dressing_a_widget() {
    let mut budget: BTreeMap<&str, usize> =
        RAW_WIDGETS_LEFT_IN_THE_SCREENS.iter().copied().collect();

    for (path, source) in sources_of("app") {
        if path.starts_with("crates/app/src/ui/") || is_nothing_but_tests(&path) {
            continue;
        }
        let found = widgets_dressed_by_hand(&source);
        let left = budget.remove(path.as_str()).unwrap_or(0);

        assert_eq!(
            found, left,
            "{path} dresses {found} widgets by hand, {left} were left to it. \
             A styled widget belongs in crates/app/src/ui/, where every screen \
             gets the same one; once one is moved there, lower the figure here.",
        );
    }

    assert!(
        budget.is_empty(),
        "these files are gone but still hold a budget: {:?}",
        budget.keys().collect::<Vec<_>>(),
    );
}

#[test]
fn a_primitive_knows_the_interface_and_nothing_else() {
    for (path, source) in sources_of("app") {
        if !path.starts_with("crates/app/src/ui/") {
            continue;
        }

        for line in imports(&source) {
            assert!(
                !line.contains("larissa_"),
                "{path} imports a workspace crate: {line}. \
                 A primitive takes plain values and hands back what the user did. \
                 Knowing the part is the screen's job.",
            );
            assert!(
                !line.contains("screens"),
                "{path} imports a screen: {line}. The arrow runs the other way.",
            );
        }
    }
}

#[test]
fn a_word_the_user_reads_is_said_without_drawing_it() {
    for (path, source) in sources_of("app") {
        if !path.starts_with("crates/app/src/wording/") {
            continue;
        }

        for line in imports(&source) {
            assert!(
                !line.contains("egui"),
                "{path} imports the interface: {line}. Wording turns a named case \
                 into a sentence and hands it back as text; how it is styled and \
                 where it is drawn is the screen's business.",
            );
            assert!(
                !line.contains("screens"),
                "{path} imports a screen: {line}. The arrow runs the other way.",
            );
            assert!(
                !reaches_the_primitives(line),
                "{path} reaches for the interface's primitives: {line}. Wording hands \
                 back what is said; a picture is drawn, and is chosen where it is drawn — \
                 the ribbon's icons are looked up in screens/ribbon/icons.rs.",
            );
        }
    }
}

#[test]
fn reaching_for_the_primitives_is_told_from_naming_them() {
    for reaching in [
        "use crate::ui::icon::{self, Icon};",
        "use crate::{lang::Catalogue, ui::icon};",
        "use super::super::ui::theme;",
    ] {
        assert!(
            reaches_the_primitives(reaching),
            "{reaching} reaches the primitives and the rule let it through",
        );
    }
    for naming in [
        "use crate::wording::dimension;",
        "use crate::lang::Catalogue;",
        "use larissa_prefs::{Command, CommandFamily};",
        "use crate::layout::build_ui;",
    ] {
        assert!(
            !reaches_the_primitives(naming),
            "{naming} reaches none of them and the rule took it for one",
        );
    }
}

#[test]
fn a_colour_of_the_shell_is_written_in_its_theme_and_nowhere_else() {
    let mut written_out = Vec::new();

    for (path, source) in sources_of("app") {
        if is_the_shell_s_theme(&path) || is_nothing_but_tests(&path) {
            continue;
        }
        for line in colours_written_out(production(&source)) {
            let code = source.lines().nth(line - 1).unwrap_or_default().trim();
            written_out.push(format!("{path}:{line}  {code}"));
        }
    }

    assert!(
        written_out.is_empty(),
        "colours written out away from the theme:\n  {}\n\
         A colour the shell draws with is a token of crates/app/src/ui/theme/: \
         name it there and reach for it, so that the palette changes in one place.",
        written_out.join("\n  "),
    );
}

#[test]
fn writing_a_colour_out_is_told_from_naming_one() {
    for (source, written_out) in [
        ("ui.colored_label(egui::Color32::RED, message);", vec![1]),
        (
            "const WARNING: egui::Color32 = egui::Color32::from_rgb(250, 220, 120);",
            vec![1],
        ),
        ("let grey = egui::Color32::from_gray(60);", vec![1]),
        ("Color32::from_rgba_unmultiplied(242, 165, 65, 33)", vec![1]),
        ("Color32::from_black_alpha(80)", vec![1]),
        ("Color32::from_hex(\"#F2A541\")", vec![1]),
        ("fill: egui::Color32::TRANSPARENT,", vec![]),
        ("fn backdrop(theme: &Theme) -> egui::Color32 {", vec![]),
        (
            "// egui::Color32::RED was the colour before the theme",
            vec![],
        ),
        ("let said = \"Color32::RED\";", vec![]),
        (
            "fn to_egui_color(color: Rgba) -> egui::Color32 {\n\
             \x20   egui::Color32::from_rgba_unmultiplied(\n\
             \x20       (color.r * 255.0).round() as u8,\n\
             \x20       (color.g * 255.0).round() as u8,\n\
             \x20       (color.b * 255.0).round() as u8,\n\
             \x20       (color.a * 255.0).round() as u8,\n\
             \x20   )\n\
             }",
            vec![],
        ),
        (
            "let quiet = theme::TEXT_QUIET;\n\
             let stroke = egui::Stroke::new(1.0, egui::Color32::WHITE);",
            vec![2],
        ),
    ] {
        assert_eq!(
            colours_written_out(source),
            written_out,
            "the lines of this source writing a colour out:\n{source}",
        );
    }
}

#[test]
fn a_presenter_never_takes_the_interface() {
    for (path, source) in sources_of("app") {
        if !path.ends_with("/state.rs") && !path.ends_with("/presenter.rs") {
            continue;
        }

        for marker in ["egui::Ui", "&mut Ui", "ui: &"] {
            assert!(
                !production(&source).contains(marker),
                "{path} mentions {marker}. A presenter holds what the screen knows \
                 and answers what the view asks; the moment it draws, it can only be \
                 tested with a window open. Drawing goes to view.rs.",
            );
        }
    }
}

#[test]
fn a_mode_keeps_what_it_knows_apart_from_what_it_draws() {
    let owed: BTreeSet<&str> = MODES_WITHOUT_A_PRESENTER.iter().copied().collect();
    let screens = workspace_root()
        .join("crates")
        .join("app")
        .join("src")
        .join("screens");

    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut folders: Vec<PathBuf> = fs::read_dir(&screens)
        .expect("a readable crates/app/src/screens")
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect();
    folders.sort();

    for folder in folders {
        let name = folder
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        // A folder holding nothing but tests.rs is a file's tests, not a mode:
        // since #362 that is where every module keeps them.
        if only_tests(&folder) {
            continue;
        }
        let split = folder.join("state.rs").exists() && folder.join("view.rs").exists();

        if owed.contains(name.as_str()) {
            seen.insert(name.clone());
            assert!(
                !split,
                "screens/{name} holds its state.rs and its view.rs now. \
                 Drop it from MODES_WITHOUT_A_PRESENTER.",
            );
            continue;
        }

        assert!(
            split,
            "screens/{name} decides and draws in the same place, so nothing it \
             decides can be checked without opening a window. A mode carries a \
             state.rs that holds what the screen knows and a view.rs that draws \
             it — screens/ribbon is the shape to copy.",
        );
    }

    let gone: Vec<&&str> = owed.iter().filter(|name| !seen.contains(**name)).collect();
    assert!(
        gone.is_empty(),
        "{gone:?} are named as owing a presenter and no such mode is left. \
         Take them out.",
    );
}

#[test]
fn the_layers_of_a_context_only_reach_downwards() {
    const DOWNWARDS: [(&str, [&str; 2]); 3] = [
        ("/model/", ["ports", "adapters"]),
        ("/ports/", ["adapters", "services"]),
        ("/services/", ["adapters", "screens"]),
    ];

    for (path, source) in every_source() {
        for (folder, forbidden) in DOWNWARDS {
            if !path.contains(folder) {
                continue;
            }
            for line in imports(&source) {
                for layer in forbidden {
                    assert!(
                        !line.split("::").any(|segment| segment.trim() == layer),
                        "{path} sits in {folder} and imports {layer}: {line}. \
                         A layer names what it needs and lets the one above wire it; \
                         see docs/code-layout.md.",
                    );
                }
            }
        }
    }
}

#[test]
fn the_places_with_no_net_are_the_ones_already_named() {
    let allowed: BTreeSet<&str> = PLACES_ALLOWED_TO_HAVE_NO_NET.iter().copied().collect();
    let listed: BTreeSet<String> = places_with_no_net().into_iter().collect();

    let joined: Vec<&String> = listed
        .iter()
        .filter(|place| !allowed.contains(place.as_str()))
        .collect();
    assert!(
        joined.is_empty(),
        "docs/code-map.md has gained {joined:?} under \"{NO_NET_HEADING}\". A place \
         with no test is not added to this repository: write the test, or say in \
         PLACES_ALLOWED_TO_HAVE_NO_NET what is owed and why.",
    );

    let paid: Vec<&&str> = allowed
        .iter()
        .filter(|place| !listed.contains(**place))
        .collect();
    assert!(
        paid.is_empty(),
        "{paid:?} carry a test now, and docs/code-map.md says so. Drop them from \
         PLACES_ALLOWED_TO_HAVE_NO_NET.",
    );
}

#[test]
fn a_sweep_of_the_drawing_answers_for_one_of_every_kind() {
    for (path, test) in OPERATIONS_THAT_SWEEP_THE_WHOLE_DRAWING {
        // The sweep is in `path`; since #362 the test that holds it honest is
        // beside it, in the module's own tests file.
        let source = [path.to_string(), beside(path)]
            .iter()
            .filter_map(|at| fs::read_to_string(workspace_root().join(at)).ok())
            .collect::<String>();
        assert!(!source.is_empty(), "a readable {path}");

        assert!(
            source.contains(&format!("fn {test}(")),
            "{path} is said to sweep the whole drawing, and defines no {test}. \
             Either the test was renamed and this line follows it, or the sweep \
             lost the one thing that kept it honest.",
        );
        assert!(
            source.contains("one_of_every_kind"),
            "{path}'s {test} does not walk one_of_every_kind, so it enumerates the \
             kinds somebody remembered. That is #317, and it is why the fixture \
             makes the compiler keep the list instead.",
        );
    }
}

#[test]
fn a_place_said_to_carry_no_test_carries_none() {
    let places = places_with_no_net();
    assert!(
        !places.is_empty(),
        "docs/code-map.md lists nothing under \"{NO_NET_HEADING}\". Either the \
         section moved and this test follows it, or the last uncovered place \
         got a test and the section goes.",
    );

    for place in places {
        let path = workspace_root().join(&place);
        assert!(
            path.exists(),
            "docs/code-map.md says {place} carries no test, and no such path is \
             left. Take the line out.",
        );

        // Since #362 a module's tests live in a file beside it rather than in
        // it, so reading the file alone would clear every entry for ever.
        let files = if path.is_dir() {
            rust_files(&path)
        } else {
            let beside = workspace_root().join(beside(&place));
            [path, beside]
                .into_iter()
                .filter(|at| at.exists())
                .collect()
        };
        let covered: Vec<String> = files
            .iter()
            .filter(|file| {
                fs::read_to_string(file)
                    .unwrap_or_default()
                    .contains("#[test]")
            })
            .map(|file| file.display().to_string())
            .collect();

        assert!(
            covered.is_empty(),
            "docs/code-map.md says {place} carries no test, and these carry one: \
             {}. The net is there now — narrow the line or drop it, and the \
             skills pointing at it stop warning about a place that is covered.",
            covered.join(", "),
        );
    }
}

/// The list `docs/code-map.md` keeps under [`NO_NET_HEADING`]. One document
/// names the uncovered places and the skills point at it, because the previous
/// arrangement — the same names written out in the map and in each skill that
/// warned about them — drifted the day a test landed, in every copy at once.
fn places_with_no_net() -> Vec<String> {
    let map = fs::read_to_string(workspace_root().join("docs").join("code-map.md"))
        .expect("a readable docs/code-map.md");
    let below = map
        .split_once(NO_NET_HEADING)
        .unwrap_or_else(|| panic!("{NO_NET_HEADING} in docs/code-map.md"))
        .1;
    let section = below.split_once("\n## ").map_or(below, |(above, _)| above);

    section
        .lines()
        .filter_map(|line| line.trim_start().strip_prefix("- `"))
        .filter_map(|rest| rest.split_once('`'))
        .map(|(path, _)| path.to_string())
        .filter(|path| path.starts_with("crates/"))
        .collect()
}

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("the workspace root, two levels above crates/app")
        .to_path_buf()
}

fn manifest(directory: &str) -> String {
    let path = workspace_root()
        .join("crates")
        .join(directory)
        .join("Cargo.toml");
    fs::read_to_string(&path).unwrap_or_else(|_| panic!("the manifest at {}", path.display()))
}

/// Every table that declares an edge, not just `[dependencies]`: a crate reached
/// only by the tests or only on one platform is still a crate this manifest
/// pulls in, and the rules below have nothing to say about it if it is invisible.
///
/// The crates a manifest reaches for, leaving out the crate itself: a crate
/// that names itself as a dev-dependency does so to switch a feature of its
/// own on for its integration tests, which reaches nothing it did not have.
fn declared_dependencies(manifest: &str) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    let mut inside = false;
    let mut in_package = false;
    let mut own = None;

    for line in manifest.lines() {
        let line = line.trim();
        if let Some(header) = table_header(line) {
            inside = declares_dependencies(header);
            in_package = header == "package";
            if let Some(name) = dependency_given_its_own_table(header) {
                names.insert(name.to_string());
            }
            continue;
        }
        if in_package
            && let Some(("name", value)) =
                line.split_once('=').map(|(key, value)| (key.trim(), value))
        {
            own = Some(value.trim().trim_matches('"').to_string());
        }
        if !inside || line.is_empty() || line.starts_with('#') {
            continue;
        }
        let name = line
            .split('=')
            .next()
            .unwrap_or_default()
            .split('.')
            .next()
            .unwrap_or_default()
            .trim();
        if !name.is_empty() {
            names.insert(name.to_string());
        }
    }
    if let Some(own) = own {
        names.remove(&own);
    }
    names
}

fn table_header(line: &str) -> Option<&str> {
    line.strip_prefix('[')?.strip_suffix(']')
}

fn declares_dependencies(header: &str) -> bool {
    matches!(
        header.rsplit('.').next(),
        Some("dependencies" | "dev-dependencies" | "build-dependencies")
    )
}

fn dependency_given_its_own_table(header: &str) -> Option<&str> {
    let (table, name) = header.rsplit_once('.')?;
    declares_dependencies(table).then_some(name)
}

fn sources_below_the_interface() -> Vec<(String, String)> {
    CRATE_DIRECTORIES
        .iter()
        .filter(|name| **name != "app")
        .flat_map(|directory| sources_of(directory))
        .collect()
}

fn every_source() -> Vec<(String, String)> {
    CRATE_DIRECTORIES
        .iter()
        .flat_map(|directory| sources_of(directory))
        .collect()
}

fn sources_of(directory: &str) -> Vec<(String, String)> {
    let root = workspace_root();
    let mut sources = Vec::new();

    for file in rust_files(&root.join("crates").join(directory).join("src")) {
        let path = file
            .strip_prefix(&root)
            .unwrap_or(&file)
            .display()
            .to_string()
            .replace('\\', "/");
        let source = fs::read_to_string(&file).expect("a readable source file");
        sources.push((path, source));
    }
    sources
}

/// Every Rust file of a crate: its sources, its integration tests, its
/// examples and its benchmarks.
fn everything_written_in(directory: &str) -> Vec<(String, String)> {
    let root = workspace_root();
    ["src", "tests", "examples", "benches"]
        .iter()
        .flat_map(|folder| rust_files(&root.join("crates").join(directory).join(folder)))
        .map(|file| {
            let path = file
                .strip_prefix(&root)
                .unwrap_or(&file)
                .display()
                .to_string()
                .replace('\\', "/");
            let source = fs::read_to_string(&file).expect("a readable source file");
            (path, source)
        })
        .collect()
}

/// Whether the code of a source names a type: the name as a word of its own,
/// not a piece of a longer one, and neither in a comment nor in a string, which
/// mention it without reaching for it. `egui` has a `Mesh` of its own, painted
/// glyphs and nothing of the matter: reached through `egui::` or `Shape::`, the
/// word is that one.
fn names_in_code(source: &str, name: &str) -> bool {
    let is_identifier = |character: char| character.is_alphanumeric() || character == '_';
    source.lines().any(|line| {
        let code = code_of(line);
        code.match_indices(name).any(|(at, _)| {
            let before = code[..at].chars().next_back();
            let after = code[at + name.len()..].chars().next();
            let egui_s_own = code[..at].ends_with("egui::") || code[..at].ends_with("Shape::");
            !before.is_some_and(is_identifier) && !after.is_some_and(is_identifier) && !egui_s_own
        })
    })
}

/// Whether the code of a source declares the module `name`, with its body
/// inline or in a file of its own, whatever its visibility.
fn declares_a_module(source: &str, name: &str) -> bool {
    source.lines().any(|line| {
        let code = code_of(line);
        let words: Vec<&str> = code
            .split(|character: char| !(character.is_alphanumeric() || character == '_'))
            .filter(|word| !word.is_empty())
            .collect();
        words.windows(2).any(|pair| pair == ["mod", name])
    })
}

/// Where the module `name`, declared in `declared_in`, would live: its file,
/// and the folder of its own modules and tests, beside the declaring file or
/// under it.
fn where_a_module_lives(declared_in: &str, name: &str) -> [String; 2] {
    let folder = match declared_in.rsplit_once('/') {
        Some((parent, "lib.rs" | "main.rs" | "mod.rs")) => parent.to_string(),
        _ => declared_in.trim_end_matches(".rs").to_string(),
    };
    [format!("{folder}/{name}.rs"), format!("{folder}/{name}")]
}

/// Whether the production code of a source names `larissa_solid::brep`, alone, in
/// a longer path, or inside a group of `larissa_solid::{…}`.
fn reaches_the_exact_kernel(source: &str) -> bool {
    let code: Vec<String> = production(source).lines().map(code_of).collect();
    let code = code.join(" ");
    let is_identifier = |character: char| character.is_alphanumeric() || character == '_';
    code.match_indices("larissa_solid::").any(|(at, prefix)| {
        !code[..at].chars().next_back().is_some_and(is_identifier)
            && path_leads_to_the_exact_kernel(&code[at + prefix.len()..])
    })
}

/// Whether what follows `larissa_solid::` starts with `brep`, or opens a group
/// one of whose items does.
fn path_leads_to_the_exact_kernel(path: &str) -> bool {
    let path = path.trim_start();
    if let Some(after) = path.strip_prefix("brep") {
        return !after
            .chars()
            .next()
            .is_some_and(|character| character.is_alphanumeric() || character == '_');
    }
    let Some(group) = path.strip_prefix('{') else {
        return false;
    };
    let (mut depth, mut item_start) = (0, 0);
    for (at, character) in group.char_indices() {
        match character {
            '{' => depth += 1,
            '}' if depth == 0 => return path_leads_to_the_exact_kernel(&group[item_start..at]),
            '}' => depth -= 1,
            ',' if depth == 0 => {
                if path_leads_to_the_exact_kernel(&group[item_start..at]) {
                    return true;
                }
                item_start = at + 1;
            }
            _ => {}
        }
    }
    false
}

/// A line with its strings blanked out and its comment cut off.
fn code_of(line: &str) -> String {
    let mut code = String::new();
    let (mut in_a_string, mut escaped) = (false, false);
    let mut characters = line.chars().peekable();
    while let Some(character) = characters.next() {
        if in_a_string {
            match (escaped, character) {
                (false, '\\') => escaped = true,
                (false, '"') => {
                    in_a_string = false;
                    code.push(' ');
                }
                _ => escaped = false,
            }
            continue;
        }
        match character {
            '"' => in_a_string = true,
            '/' if characters.peek() == Some(&'/') => break,
            _ => code.push(character),
        }
    }
    code
}

/// Whether an import names the `ui` module of the shell, alone, in a longer
/// path, or inside a group.
fn reaches_the_primitives(line: &str) -> bool {
    line.split(|character: char| !(character.is_alphanumeric() || character == '_'))
        .any(|segment| segment == "ui")
}

fn imports(source: &str) -> Vec<&str> {
    production(source)
        .lines()
        .map(str::trim)
        .filter(|line| line.starts_with("use ") || line.starts_with("pub use "))
        .collect()
}

fn widgets_dressed_by_hand(source: &str) -> usize {
    let body = production(source);
    WIDGETS_A_SCREEN_SHOULD_NOT_DRESS
        .iter()
        .map(|widget| body.matches(widget).count())
        .sum()
}

fn is_the_shell_s_theme(path: &str) -> bool {
    path == "crates/app/src/ui/theme.rs" || path.starts_with("crates/app/src/ui/theme/")
}

/// The lines of a source where an `egui::Color32` is written out: a named
/// colour other than `TRANSPARENT`, or a constructor handed nothing but
/// numbers — or a string, which is all `from_hex` takes. A constructor handed
/// values converts a colour someone chose rather than writing one, and is left
/// alone, as is a mention in a comment or a string.
fn colours_written_out(source: &str) -> Vec<usize> {
    let lines: Vec<String> = source.lines().map(code_of).collect();
    let code = lines.join("\n");
    let line_of = |offset: usize| code[..offset].matches('\n').count() + 1;
    let is_identifier = |character: char| character.is_alphanumeric() || character == '_';

    let mut found = Vec::new();
    for (at, path) in code.match_indices("Color32::") {
        if code[..at].chars().next_back().is_some_and(is_identifier) {
            continue;
        }
        let after = &code[at + path.len()..];
        let item: String = after.chars().take_while(|&c| is_identifier(c)).collect();
        let named = !item.is_empty()
            && item != "TRANSPARENT"
            && item
                .chars()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_');
        let built_of_numbers = item.starts_with("from_")
            && arguments_of(&after[item.len()..]).is_some_and(|arguments| {
                arguments.iter().all(|argument| {
                    argument.is_empty()
                        || (argument.starts_with(|c: char| c.is_ascii_digit())
                            && argument.chars().all(|c| is_identifier(c) || c == '.'))
                })
            });
        if named || built_of_numbers {
            found.push(line_of(at));
        }
    }
    found
}

/// The arguments of the call `text` opens on, split at the commas that are
/// not inside a nested call, each trimmed.
fn arguments_of(text: &str) -> Option<Vec<String>> {
    let inside = text.trim_start().strip_prefix('(')?;
    let (mut depth, mut arguments, mut current) = (0usize, Vec::new(), String::new());
    for character in inside.chars() {
        match character {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' if depth == 0 => {
                arguments.push(current.trim().to_string());
                return Some(arguments);
            }
            ')' | ']' | '}' => depth -= 1,
            ',' if depth == 0 => {
                arguments.push(current.trim().to_string());
                current.clear();
                continue;
            }
            _ => {}
        }
        current.push(character);
    }
    None
}

fn rust_files(directory: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let mut pending = vec![directory.to_path_buf()];

    while let Some(current) = pending.pop() {
        let Ok(entries) = fs::read_dir(&current) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                pending.push(path);
            } else if path.extension().is_some_and(|extension| extension == "rs") {
                files.push(path);
            }
        }
    }
    files.sort();
    files
}

/// The tests of a module, which live in a file of its own name since #362.
fn beside(path: &str) -> String {
    format!("{}/tests.rs", path.trim_end_matches(".rs"))
}

/// Whether a folder holds a module's tests and nothing else.
fn only_tests(folder: &Path) -> bool {
    fs::read_dir(folder)
        .map(|entries| {
            entries
                .flatten()
                .all(|entry| entry.file_name() == "tests.rs")
        })
        .unwrap_or(false)
}

/// What a file weighs against the budget: its lines, minus the ones that start
/// with `//!` once trimmed. The documentation of a module says what the module
/// is; it is not code. `///` and `//` stay, being part of the code they sit by.
fn lines_that_weigh(source: &str) -> usize {
    source
        .lines()
        .filter(|line| !line.trim().starts_with("//!"))
        .count()
}

/// What the budget has against a file of this length, or nothing.
///
/// A test file is not weighed. The figure says a file holds one responsibility,
/// and a tests.rs holds exactly one — checking the module beside it; applied
/// there it stops measuring a responsibility and starts measuring coverage.
fn what_the_budget_says(
    path: &str,
    length: usize,
    budgets: &BTreeMap<&str, usize>,
) -> Option<String> {
    if is_nothing_but_tests(path) {
        return None;
    }
    let Some(budget) = budgets.get(path) else {
        return (length > LINE_BUDGET).then(|| {
            format!(
                "{path} is {length} lines, past the {LINE_BUDGET} a single responsibility fits \
                 in. Split it, or say here what it is that it does."
            )
        });
    };
    if length > *budget {
        return Some(format!(
            "{path} grew from {budget} lines to {length}. It was already too long: \
             what you are adding belongs somewhere else."
        ));
    }
    (length <= LINE_BUDGET).then(|| {
        format!(
            "{path} is down to {length} lines, back under the budget. \
             Drop it from FILES_OVER_THE_LINE_BUDGET."
        )
    })
}

/// A file that holds nothing but tests. Since #362 every module keeps them in
/// a `tests.rs` beside it, and a long one is carved by subject into a `tests/`
/// folder under that.
///
/// The `mod tests;` line above is what is read, rather than the name alone: a
/// `tests.rs` nobody declared under `#[cfg(test)]` ships, and would be a hole
/// in every rule below that skips it.
fn is_nothing_but_tests(path: &str) -> bool {
    // A module's tests may be carved by subject, one file each, under the
    // tests file that declares them — which is how the drawing's own are kept.
    if let Some((folder, _)) = path.rsplit_once('/')
        && let Some(above) = folder.strip_suffix("/tests")
    {
        return is_nothing_but_tests(&format!("{above}/tests.rs"));
    }
    if !path.ends_with("/tests.rs") {
        return false;
    }
    let folder = match path.strip_suffix("/tests.rs") {
        Some(folder) => folder,
        None => return false,
    };
    [format!("{folder}.rs"), format!("{folder}/mod.rs")]
        .iter()
        .filter_map(|above| fs::read_to_string(workspace_root().join(above)).ok())
        .any(|source| declares_tests_under_cfg(&source))
}

/// Whether `mod tests;` in this source is behind `#[cfg(test)]`, whatever sits
/// between the two lines.
fn declares_tests_under_cfg(source: &str) -> bool {
    let Some(declaration) = source.find("mod tests;") else {
        return false;
    };
    source[..declaration]
        .rsplit_once("#[cfg(test)]")
        .is_some_and(|(_, between)| matches!(between.trim(), "" | "pub" | "pub(crate)"))
}

/// What ships, without the tests that check it. A French sentence or a hand-made
/// widget in a `#[cfg(test)]` module reaches no user and dresses no screen.
fn production(source: &str) -> &str {
    match source.find("#[cfg(test)]") {
        Some(offset) => &source[..offset],
        None => source,
    }
}

fn reader_text_in(source: &str) -> Vec<(usize, String)> {
    let mut found = Vec::new();
    for (index, line) in production(source).lines().enumerate() {
        for literal in literals_of(line) {
            if is_reader_text(literal, line) {
                found.push((index + 1, literal.to_string()));
            }
        }
    }
    found
}

/// What [`reader_text_in`] finds, minus the lone glyphs: `mark()` draws `T` for
/// a tangency and `X` for a fixed point, and a language file has nothing to say
/// about either.
fn sentences_written_out(source: &str) -> Vec<(usize, String)> {
    reader_text_in(source)
        .into_iter()
        .filter(|(_, literal)| literal.chars().count() > 1)
        .collect()
}

fn literals_of(line: &str) -> Vec<&str> {
    if line.trim_start().starts_with("//") {
        return Vec::new();
    }
    line.split('"').skip(1).step_by(2).collect()
}

fn is_a_french_letter(character: char) -> bool {
    matches!(
        character,
        'é' | 'è'
            | 'ê'
            | 'ë'
            | 'à'
            | 'â'
            | 'ç'
            | 'ù'
            | 'û'
            | 'ô'
            | 'î'
            | 'ï'
            | 'œ'
            | 'É'
            | 'È'
            | 'À'
            | 'Ç'
            | '«'
            | '»'
    )
}

fn is_reader_text(literal: &str, line: &str) -> bool {
    if speaks_to_a_developer(line) {
        return false;
    }
    literal.chars().any(is_a_french_letter)
        || is_a_capitalised_word(literal)
        || holds_two_words(literal)
}

/// Where a sentence is aimed at whoever is reading the crash, not at whoever is
/// using the software. `language.rs` is what keeps those in English.
fn speaks_to_a_developer(line: &str) -> bool {
    SPOKEN_TO_A_DEVELOPER
        .iter()
        .any(|position| line.contains(position))
}

fn holds_two_words(text: &str) -> bool {
    text.split(' ').filter(|word| is_a_word(word)).count() > 1
}

fn is_a_word(text: &str) -> bool {
    text.chars().count() > 1 && text.chars().all(char::is_alphabetic)
}

fn is_a_capitalised_word(text: &str) -> bool {
    let mut characters = text.chars();
    matches!(characters.next(), Some(first) if first.is_uppercase())
        && characters.all(char::is_lowercase)
}

#[test]
fn a_french_label_with_no_accent_is_still_text_a_reader_sees() {
    assert!(is_reader_text(
        "Enregistrer",
        "    let _ = \"Enregistrer\";"
    ));
}

#[test]
fn two_words_side_by_side_are_text_a_reader_sees() {
    assert!(is_reader_text(
        "Sans titre",
        "        \"Sans titre\".to_string()"
    ));
}

#[test]
fn a_sentence_only_a_developer_reads_stays_where_it_is() {
    assert!(!is_reader_text(
        "part file has no entry named {0}",
        "    #[error(\"part file has no entry named {0}\")]",
    ));
    assert!(!is_reader_text(
        "a cube tangent always points at another face",
        "        .expect(\"a cube tangent always points at another face\");",
    ));
}

#[test]
fn one_accented_word_on_its_own_is_text_a_reader_sees() {
    assert!(is_reader_text("créé", "    let _ = \"créé\";"));
}

#[test]
fn what_only_a_machine_reads_is_left_where_it_is() {
    for token in [
        "part.json",
        "lpart",
        "cao_scene_pipeline_layout",
        "shaders/scene.wgsl",
        "Theme::default_fixed",
        "test-support",
        "default_segment_snap_pixels",
        "{wanted} {suffix}",
        "{value:.1}",
        "CAO",
        "mm",
    ] {
        assert!(
            !is_reader_text(token, &format!("        \"{token}\"")),
            "{token} is a machine token and the rule took it for a sentence",
        );
    }
}
