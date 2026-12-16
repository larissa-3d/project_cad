//! What prefs · toolbar.rs is held to.
//!
//! Closes #731. How the ribbon draws what is stored here is held in
//! `crates/app/tests/ribbon_groups.rs`.
//! - The size is a setting of the group: large buttons, or small ones on 2 or
//!   3 rows — `a_group_built_without_a_size_is_large`
//! - stored with the toolbar layout —
//!   `a_group_s_size_is_stored_with_the_toolbar_layout`
//! - the default layout sets it: `edit` small on 2 rows, `drawing`, `extrusion`,
//!   `export` and `sketch` large — `the_default_layout_sets_the_size_of_each_group`,
//!   which now holds the groups of #732 too
//! - decided: a group can ask to be one split button whatever its depth, with
//!   a fourth size `Menu`, which `stl` carries —
//!   `the_stl_group_asks_to_be_one_split_button`
//! - editing it in the preferences — no test: out of scope, the issue of the
//!   toolbar editor; until then the default layout sets it
//! - every command of today's ribbon is still there, at the same place in the
//!   tree — no test: #732 regroups the default tree, and what it holds is held
//!   by `the_default_sketch_tab_holds_its_five_groups_and_their_commands_in_order`
//!   `the_default_extrusion_tab_holds_its_five_groups_and_their_commands_in_order`
//!   and `the_default_export_tab_holds_one_stl_split_and_the_step_export`
//! - old settings are ignored — no test: no migration is written, and the
//!   tests that old settings open on defaults, in `profiles/tests.rs`, stand
//!
//! Closes #747 — the whole transcription is in
//! `crates/app/tests/the_toolbar_editor.rs`; these bullets are the tree's.
//! - A node is dragged: an insertion line appears between two siblings of any
//!   level and dropping there puts the node there; dropping on a group makes it
//!   that group's last child —
//!   `a_node_let_go_between_two_siblings_lands_between_them`,
//!   `a_node_let_go_between_two_siblings_of_another_level_lands_there`,
//!   `a_node_let_go_on_a_group_becomes_its_last_child`
//! - Dropping a group into itself or one of its descendants is refused: the bar
//!   does not change —
//!   `a_group_let_go_within_itself_is_refused_and_the_bar_does_not_change`. A
//!   moved node stays selected at its new place — the place is the path the
//!   move returns, even when the node's own departure shifts where it goes:
//!   further down the same list, into a later sibling, past the last tab —
//!   `a_node_moved_past_its_own_place_is_found_at_the_path_the_move_returns`;
//!   that the selection takes it is the screen's
//! - Top-level entries are groups only: dropping a command or a separator at
//!   the root is refused —
//!   `a_command_or_a_separator_let_go_at_the_root_is_refused`, and a group is
//!   not — `a_group_let_go_between_two_tabs_becomes_a_tab`. Found in review:
//!   « Dégrouper » held to the same rule — a command or a separator held by a
//!   tab does not come out to the root,
//!   `a_command_or_a_separator_held_by_a_tab_does_not_come_out_to_the_root`,
//!   and anything else comes out just after the group holding it, as before —
//!   `an_entry_comes_back_out_next_to_the_group_holding_it`
//! - The right-hand list shows only the commands absent from the tree, under
//!   their family. A command added to the bar leaves the list; a command
//!   removed from the bar comes back to it — which commands are outside, in
//!   the order of `Command::ALL`, which runs family by family —
//!   `the_commands_outside_the_default_bar_follow_the_order_of_all`,
//!   `a_command_put_in_the_bar_is_no_longer_outside_and_comes_back_once_taken_out`;
//!   a command the bar holds twice comes back once both are taken out
//! - « Ajouter » puts the command in the selected group, or in the group
//!   holding the selection; with no selection, in the first group of the bar —
//!   at the end of that group, as « Ajouter » does today —
//!   `adding_puts_the_command_at_the_end_of_the_selected_group`,
//!   `adding_beside_a_selected_command_puts_it_at_the_end_of_the_group_holding_it`,
//!   `adding_with_nothing_selected_puts_it_at_the_end_of_the_first_group`.
//!   Decided when the work opened: a bar holding no group has nowhere to take
//!   a command, the root taking groups only, and adding is refused —
//!   `adding_to_a_bar_holding_no_group_is_refused_and_changes_nothing`
//! - A command of the list can also be dragged into the tree, under the rules 6
//!   to 8 — `a_command_from_the_list_lands_where_it_is_let_go_but_never_at_the_root`

use super::*;

fn layout() -> ToolbarLayout {
    ToolbarLayout {
        items: vec![
            Item::Command(Command::Undo),
            Item::group("G", vec![Item::Command(Command::Redo)]),
            Item::Command(Command::NewSketch),
        ],
        ..ToolbarLayout::default()
    }
}

#[test]
fn an_entry_is_found_by_its_path() {
    let layout = layout();
    assert_eq!(layout.at(&[0]), Some(&Item::Command(Command::Undo)));
    assert_eq!(layout.at(&[1, 0]), Some(&Item::Command(Command::Redo)));
    assert_eq!(layout.at(&[9]), None);
    assert_eq!(layout.at(&[0, 0]), None, "a command has no children");
}

#[test]
fn shifting_swaps_with_the_neighbour() {
    let mut layout = layout();
    assert_eq!(layout.shift(&[0], true), Some(vec![1]));
    assert_eq!(layout.at(&[1]), Some(&Item::Command(Command::Undo)));
    assert_eq!(layout.shift(&[0], false), None, "nothing before the first");
}

/// Groups within groups within groups : nesting has no floor.
#[test]
fn nesting_goes_as_deep_as_asked() {
    let mut layout = ToolbarLayout {
        items: vec![
            Item::group("A", vec![]),
            Item::group("B", vec![]),
            Item::Command(Command::Undo),
        ],
        ..ToolbarLayout::default()
    };

    assert_eq!(layout.nest(&[2]), Some(vec![1, 0]), "into B");
    assert_eq!(layout.nest(&[1]), Some(vec![0, 0]), "B into A");
    assert_eq!(layout.at(&[0, 0, 0]), Some(&Item::Command(Command::Undo)));
}

#[test]
fn an_entry_comes_back_out_next_to_the_group_holding_it() {
    let mut bar = two_tabs();
    assert_eq!(bar.unnest(&[0, 1, 1]), Some(vec![0, 2]), "a2x out of a2");
    assert!(
        matches!(bar.at(&[0, 2]), Some(Item::Group { name, .. }) if name == "a2x"),
        "a2x is not just after a2: {:?}",
        bar.at(&[0, 2]),
    );
    assert_eq!(bar.unnest(&[0, 0, 0]), Some(vec![0, 1]), "Undo out of a1");
    assert_eq!(bar.at(&[0, 1]), Some(&Item::Command(Command::Undo)));
    assert_eq!(bar.unnest(&[0]), None, "already at the root");
}

#[test]
fn a_command_or_a_separator_held_by_a_tab_does_not_come_out_to_the_root() {
    let tab = || ToolbarLayout {
        items: vec![Item::group(
            "T",
            vec![
                Item::Command(Command::Undo),
                Item::Separator,
                Item::group("g", vec![Item::Command(Command::Redo)]),
            ],
        )],
        ..ToolbarLayout::default()
    };
    let mut out = tab();
    assert_eq!(
        out.unnest(&[0, 2]),
        Some(vec![1]),
        "the group g comes out of its tab, a tab of its own",
    );

    for (path, what) in [
        (vec![0, 0], "the command Undo"),
        (vec![0, 1], "the separator"),
    ] {
        let mut bar = tab();
        assert_eq!(
            bar.unnest(&path),
            None,
            "{what}, held by the tab T, came out to the root"
        );
        assert_eq!(bar, tab(), "{what} was refused, and the bar changed");
    }
}

#[test]
fn nesting_needs_a_group_to_go_into() {
    let mut layout = layout();
    assert_eq!(layout.nest(&[1]), None, "what comes before it is a command");
}

#[test]
fn an_entry_can_be_taken_out_and_put_back() {
    let mut layout = layout();
    let taken = layout
        .remove(&[1, 0])
        .expect("the command inside the group");
    assert_eq!(taken, Item::Command(Command::Redo));
    assert_eq!(
        layout.insert(taken, Landing::Onto(vec![1])),
        Some(vec![1, 0])
    );
    assert_eq!(layout.at(&[1, 0]), Some(&Item::Command(Command::Redo)));
}

#[test]
fn only_a_group_can_be_renamed() {
    let mut layout = layout();
    assert!(layout.rename(&[1], "Other".to_string()));
    assert!(matches!(layout.at(&[1]), Some(Item::Group { name, .. }) if name == "Other"));
    assert!(!layout.rename(&[0], "Nothing".to_string()));
}

fn size_of(items: &[Item], wanted: &str) -> Option<GroupSize> {
    items.iter().find_map(|item| match item {
        Item::Group { name, size, .. } if name == wanted => Some(*size),
        Item::Group { items, .. } => size_of(items, wanted),
        _ => None,
    })
}

#[test]
fn a_group_built_without_a_size_is_large() {
    let group = [Item::group("G", vec![])];
    assert_eq!(size_of(&group, "G"), Some(GroupSize::Large));
}

#[test]
fn a_group_s_size_is_stored_with_the_toolbar_layout() {
    for size in [
        GroupSize::Large,
        GroupSize::SmallTwoRows,
        GroupSize::SmallThreeRows,
        GroupSize::Menu,
    ] {
        let saved = ToolbarLayout {
            items: vec![Item::Group {
                name: "G".to_string(),
                size,
                items: vec![Item::Command(Command::Undo)],
            }],
            ..ToolbarLayout::default()
        };

        let written = serde_json::to_string(&saved).expect("a layout writes itself out");
        let read: ToolbarLayout =
            serde_json::from_str(&written).expect("a layout reads itself back");

        assert_eq!(
            size_of(&read.items, "G"),
            Some(size),
            "read back from {written}"
        );
    }
}

#[test]
fn the_default_layout_sets_the_size_of_each_group() {
    let layout = ToolbarLayout::default();
    for (group, expected) in [
        ("new_sketch", GroupSize::Large),
        ("drawing", GroupSize::Large),
        ("dimensions", GroupSize::SmallThreeRows),
        ("modify", GroupSize::SmallThreeRows),
        ("edit", GroupSize::SmallTwoRows),
        ("extrusion", GroupSize::Large),
        ("edges", GroupSize::Large),
        ("export", GroupSize::Large),
        ("sketch", GroupSize::Large),
    ] {
        assert_eq!(
            size_of(&layout.items, group),
            Some(expected),
            "the group {group:?}"
        );
    }
}

#[test]
fn the_stl_group_asks_to_be_one_split_button() {
    let layout = ToolbarLayout::default();
    assert_eq!(size_of(&layout.items, "stl"), Some(GroupSize::Menu));
}

fn places(items: &[Item], within: &str) -> Vec<String> {
    items
        .iter()
        .flat_map(|item| match item {
            Item::Command(command) => vec![format!("{within}/{command:?}")],
            Item::Separator => vec![format!("{within}/|")],
            Item::Group { name, items, .. } => places(items, &format!("{within}/{name}")),
        })
        .collect()
}

fn tab<'a>(layout: &'a ToolbarLayout, name: &str) -> &'a [Item] {
    layout
        .items
        .iter()
        .find_map(|item| match item {
            Item::Group {
                name: named, items, ..
            } if named == name => Some(items.as_slice()),
            _ => None,
        })
        .unwrap_or_else(|| panic!("the default layout has no tab {name:?}"))
}

fn groups_of(items: &[Item]) -> Vec<(&str, GroupSize)> {
    items
        .iter()
        .filter_map(|item| match item {
            Item::Group { name, size, .. } => Some((name.as_str(), *size)),
            _ => None,
        })
        .collect()
}

#[test]
fn the_default_sketch_tab_holds_its_five_groups_and_their_commands_in_order() {
    let layout = ToolbarLayout::default();
    let sketch = tab(&layout, "sketch");

    assert_eq!(
        groups_of(sketch),
        [
            ("new_sketch", GroupSize::Large),
            ("drawing", GroupSize::Large),
            ("dimensions", GroupSize::SmallThreeRows),
            ("modify", GroupSize::SmallThreeRows),
            ("edit", GroupSize::SmallTwoRows),
        ],
    );
    assert_eq!(
        places(sketch, ""),
        [
            "/new_sketch/NewSketch",
            "/drawing/ToolSelect",
            "/drawing/ToolLine",
            "/drawing/ToolLineSymmetric",
            "/drawing/ToolRectangle",
            "/drawing/ToolCircle",
            "/drawing/circles/CircleCenter",
            "/drawing/circles/CircleTwoPoints",
            "/drawing/circles/CircleThreePoints",
            "/drawing/circles/CircleTwoTangents",
            "/drawing/circles/CircleThreeTangents",
            "/drawing/ToolArc",
            "/drawing/arcs/ArcByCenter",
            "/drawing/arcs/ArcByEnds",
            "/drawing/ToolEllipse",
            "/drawing/ellipses/EllipseByCentre",
            "/drawing/ellipses/EllipseByEnds",
            "/drawing/ToolPoint",
            "/dimensions/ToolDimension",
            "/dimensions/ToolMeasure",
            "/dimensions/constraints/RulePerpendicular",
            "/dimensions/constraints/RuleParallel",
            "/dimensions/constraints/RuleEqual",
            "/dimensions/constraints/RuleCoincident",
            "/dimensions/constraints/RuleCollinear",
            "/dimensions/constraints/RuleTangent",
            "/dimensions/constraints/RuleMidpoint",
            "/dimensions/constraints/RuleFixed",
            "/dimensions/constraints/RuleConcentric",
            "/modify/ToolTrim",
            "/modify/ToolSplit",
            "/modify/ToolMirror",
            "/modify/ToolFillet",
            "/modify/ToolChamfer",
            "/modify/chamfers/ChamferEqual",
            "/modify/chamfers/ChamferAngled",
            "/modify/chamfers/ChamferSided",
            "/modify/ToggleConstruction",
            "/modify/ToolCircularPattern",
            "/modify/ToolRectangularPattern",
            "/edit/Undo",
            "/edit/Redo",
        ],
    );
}

#[test]
fn the_default_extrusion_tab_holds_its_five_groups_and_their_commands_in_order() {
    let layout = ToolbarLayout::default();
    let extrusion = tab(&layout, "extrusion");

    assert_eq!(
        groups_of(extrusion),
        [
            ("matter", GroupSize::Large),
            ("shape", GroupSize::Large),
            ("edges", GroupSize::Large),
            ("measure", GroupSize::Large),
            ("edit", GroupSize::SmallTwoRows),
        ],
    );
    assert_eq!(
        places(extrusion, ""),
        [
            "/matter/ExtrusionAdd",
            "/matter/ExtrusionCut",
            "/shape/ExtrusionStraight",
            "/shape/ExtrusionRevolution",
            "/edges/ToolChamfer",
            "/edges/ToolFillet",
            "/measure/ToolMeasure",
            "/edit/Undo",
            "/edit/Redo",
        ],
    );
}

#[test]
fn the_default_export_tab_holds_one_stl_split_and_the_step_export() {
    let layout = ToolbarLayout::default();
    let export = tab(&layout, "export");

    assert_eq!(groups_of(export), [("formats", GroupSize::Large)]);
    assert_eq!(
        places(export, ""),
        [
            "/formats/stl/ExportStlCoarse",
            "/formats/stl/ExportStlNormal",
            "/formats/stl/ExportStlFine",
            "/formats/ExportStep",
        ],
    );
}

#[test]
fn the_four_moved_commands_are_nowhere_in_the_default_tree_and_keep_their_keys() {
    const MOVED: [Command; 4] = [
        Command::Reframe,
        Command::SectionView,
        Command::NextMatterInFront,
        Command::FinishSketch,
    ];

    let held = places(&ToolbarLayout::default().items, "");
    let found: Vec<&String> = held
        .iter()
        .filter(|place| {
            MOVED
                .iter()
                .any(|command| place.ends_with(&format!("/{command:?}")))
        })
        .collect();
    assert!(found.is_empty(), "the default tree still holds {found:?}");

    for command in MOVED {
        assert!(
            Command::ALL.contains(&command),
            "{command:?} stopped being a command",
        );
    }
    let keys = crate::Shortcuts::default();
    assert_eq!(
        keys.chord_for(Command::Reframe),
        Some(crate::Chord::new(crate::Key::F)),
    );
    assert_eq!(
        keys.chord_for(Command::FinishSketch),
        Some(crate::Chord::new(crate::Key::Enter)),
    );
}

/// Two tabs, deep enough to move things across levels:
///
/// ```text
/// [0]   A                  [1]   B
/// [0,0]   a1               [1,0]   b1
/// [0,0,0]   Undo           [1,0,0]   ExportStep
/// [0,0,1]   Redo           [1,0,1]   |
/// [0,0,2]   NewSketch
/// [0,1]   a2
/// [0,1,0]   ToolLine
/// [0,1,1]   a2x
/// [0,1,1,0]   ToolArc
/// ```
fn two_tabs() -> ToolbarLayout {
    use Command as C;
    ToolbarLayout {
        items: vec![
            Item::group(
                "A",
                vec![
                    Item::group(
                        "a1",
                        vec![
                            Item::Command(C::Undo),
                            Item::Command(C::Redo),
                            Item::Command(C::NewSketch),
                        ],
                    ),
                    Item::group(
                        "a2",
                        vec![
                            Item::Command(C::ToolLine),
                            Item::group("a2x", vec![Item::Command(C::ToolArc)]),
                        ],
                    ),
                ],
            ),
            Item::group(
                "B",
                vec![Item::group(
                    "b1",
                    vec![Item::Command(C::ExportStep), Item::Separator],
                )],
            ),
        ],
        ..ToolbarLayout::default()
    }
}

#[test]
fn a_node_let_go_between_two_siblings_lands_between_them() {
    let mut bar = two_tabs();

    let moved = bar.move_to(&[0, 0, 0], Landing::Between(vec![0, 0, 2]));

    assert_eq!(
        places(&bar.items, ""),
        [
            "/A/a1/Redo",
            "/A/a1/Undo",
            "/A/a1/NewSketch",
            "/A/a2/ToolLine",
            "/A/a2/a2x/ToolArc",
            "/B/b1/ExportStep",
            "/B/b1/|",
        ],
        "Undo, let go on the line between Redo and NewSketch",
    );
    assert_eq!(moved, Some(vec![0, 0, 1]));
}

#[test]
fn a_node_let_go_between_two_siblings_of_another_level_lands_there() {
    let mut deeper = two_tabs();
    let moved = deeper.move_to(&[0, 0, 1], Landing::Between(vec![0, 1, 1, 0]));
    assert_eq!(
        places(&deeper.items, ""),
        [
            "/A/a1/Undo",
            "/A/a1/NewSketch",
            "/A/a2/ToolLine",
            "/A/a2/a2x/Redo",
            "/A/a2/a2x/ToolArc",
            "/B/b1/ExportStep",
            "/B/b1/|",
        ],
        "Redo, let go on the line above ToolArc, one level down",
    );
    assert_eq!(moved, Some(vec![0, 1, 1, 0]));

    let mut shallower = two_tabs();
    let moved = shallower.move_to(&[0, 1, 1], Landing::Between(vec![1, 0]));
    assert_eq!(
        places(&shallower.items, ""),
        [
            "/A/a1/Undo",
            "/A/a1/Redo",
            "/A/a1/NewSketch",
            "/A/a2/ToolLine",
            "/B/a2x/ToolArc",
            "/B/b1/ExportStep",
            "/B/b1/|",
        ],
        "the group a2x, let go on the line above b1, in the other tab and one level up",
    );
    assert_eq!(moved, Some(vec![1, 0]));
}

#[test]
fn a_node_let_go_on_a_group_becomes_its_last_child() {
    let mut command = two_tabs();
    let moved = command.move_to(&[0, 0, 0], Landing::Onto(vec![0, 1]));
    assert_eq!(
        places(&command.items, ""),
        [
            "/A/a1/Redo",
            "/A/a1/NewSketch",
            "/A/a2/ToolLine",
            "/A/a2/a2x/ToolArc",
            "/A/a2/Undo",
            "/B/b1/ExportStep",
            "/B/b1/|",
        ],
        "Undo, let go on the group a2",
    );
    assert_eq!(moved, Some(vec![0, 1, 2]));

    let mut group = two_tabs();
    let moved = group.move_to(&[0, 1], Landing::Onto(vec![1, 0]));
    assert_eq!(
        places(&group.items, ""),
        [
            "/A/a1/Undo",
            "/A/a1/Redo",
            "/A/a1/NewSketch",
            "/B/b1/ExportStep",
            "/B/b1/|",
            "/B/b1/a2/ToolLine",
            "/B/b1/a2/a2x/ToolArc",
        ],
        "the group a2, let go on the group b1 of the other tab",
    );
    assert_eq!(moved, Some(vec![1, 0, 2]));
}

#[test]
fn a_group_let_go_within_itself_is_refused_and_the_bar_does_not_change() {
    let mut elsewhere = two_tabs();
    assert_eq!(
        elsewhere.move_to(&[0, 1], Landing::Onto(vec![0, 0])),
        Some(vec![0, 0, 3]),
        "the group a2 goes into its sibling a1: only within itself is it refused",
    );

    for (from, landing) in [
        (vec![0, 1], Landing::Onto(vec![0, 1])),
        (vec![0, 1], Landing::Onto(vec![0, 1, 1])),
        (vec![0, 1], Landing::Between(vec![0, 1, 0])),
        (vec![0, 1], Landing::Between(vec![0, 1, 1, 1])),
        (vec![0], Landing::Onto(vec![0, 0])),
    ] {
        let said = format!("the group at {from:?} let go {landing:?}");
        let mut bar = two_tabs();

        let refused = bar.move_to(&from, landing);

        assert_eq!(refused, None, "{said} was taken");
        assert_eq!(bar, two_tabs(), "{said} changed the bar");
    }
}

#[test]
fn a_node_moved_past_its_own_place_is_found_at_the_path_the_move_returns() {
    for (from, landing, expected) in [
        (
            vec![0, 0, 0],
            Landing::Between(vec![0, 0, 3]),
            vec![0, 0, 2],
        ),
        (vec![0, 0], Landing::Onto(vec![0, 1]), vec![0, 0, 2]),
        (
            vec![0, 0],
            Landing::Between(vec![0, 1, 1, 0]),
            vec![0, 0, 1, 0],
        ),
        (vec![0], Landing::Between(vec![2]), vec![1]),
    ] {
        let said = format!("the node at {from:?} let go {landing:?}");
        let mut bar = two_tabs();
        let taken = bar.at(&from).cloned();

        let moved = bar.move_to(&from, landing);

        assert_eq!(moved, Some(expected), "{said}");
        let moved = moved.unwrap_or_default();
        assert_eq!(
            bar.at(&moved).cloned(),
            taken,
            "{said} is not where the move says"
        );
    }
}

#[test]
fn a_command_or_a_separator_let_go_at_the_root_is_refused() {
    let mut nested = two_tabs();
    assert_eq!(
        nested.move_to(&[0, 0, 0], Landing::Between(vec![1, 0, 1])),
        Some(vec![1, 0, 1]),
        "Undo goes between ExportStep and the separator: only the root refuses it",
    );

    for (from, landing) in [
        (vec![0, 0, 0], Landing::Between(vec![1])),
        (vec![0, 0, 0], Landing::Between(vec![0])),
        (vec![0, 0, 0], Landing::Between(vec![2])),
        (vec![1, 0, 1], Landing::Between(vec![1])),
    ] {
        let said = format!("the entry at {from:?} let go {landing:?}");
        let mut bar = two_tabs();

        let refused = bar.move_to(&from, landing);

        assert_eq!(refused, None, "{said} was taken");
        assert_eq!(bar, two_tabs(), "{said} changed the bar");
    }
}

#[test]
fn a_group_let_go_between_two_tabs_becomes_a_tab() {
    let mut bar = two_tabs();

    let moved = bar.move_to(&[0, 1], Landing::Between(vec![1]));

    assert_eq!(
        places(&bar.items, ""),
        [
            "/A/a1/Undo",
            "/A/a1/Redo",
            "/A/a1/NewSketch",
            "/a2/ToolLine",
            "/a2/a2x/ToolArc",
            "/B/b1/ExportStep",
            "/B/b1/|",
        ],
        "the group a2, let go on the line between the tabs A and B",
    );
    assert_eq!(moved, Some(vec![1]));
}

#[test]
fn the_commands_outside_the_default_bar_follow_the_order_of_all() {
    use Command as C;
    assert_eq!(
        ToolbarLayout::default().commands_outside(),
        [
            C::FinishSketch,
            C::Reframe,
            C::OriginView,
            C::NextMatterInFront,
            C::SectionView,
            C::CompactHistory,
            C::SelectAll,
            C::SwapChamferSides,
            C::DimensionAuto,
            C::DimensionPointToPoint,
            C::DimensionLength,
            C::DimensionAngle,
            C::DimensionRadius,
            C::ExtrusionApply,
            C::ExtrusionCancel,
            C::BlendApply,
            C::ToggleHistory,
            C::ToggleToolbarDocked,
        ],
    );
}

#[test]
fn a_command_put_in_the_bar_is_no_longer_outside_and_comes_back_once_taken_out() {
    use Command as C;
    let mut bar = two_tabs();
    let outside = |bar: &ToolbarLayout, command| bar.commands_outside().contains(&command);
    assert!(
        outside(&bar, C::DimensionAuto),
        "a command the bar does not hold is outside it",
    );

    assert_eq!(
        bar.insert(Item::Command(C::DimensionAuto), Landing::Onto(vec![0, 0])),
        Some(vec![0, 0, 3]),
    );
    assert!(
        !outside(&bar, C::DimensionAuto),
        "put in the group a1, and still outside the bar",
    );
    assert_eq!(
        bar.remove(&[0, 0, 3]),
        Some(Item::Command(C::DimensionAuto))
    );
    assert!(
        outside(&bar, C::DimensionAuto),
        "taken out of the bar, and not outside it",
    );

    assert_eq!(
        bar.insert(Item::Command(C::Undo), Landing::Onto(vec![1, 0])),
        Some(vec![1, 0, 2]),
    );
    assert_eq!(bar.remove(&[0, 0, 0]), Some(Item::Command(C::Undo)));
    assert!(
        !outside(&bar, C::Undo),
        "the group b1 still holds Undo, and Undo is outside the bar",
    );
    assert_eq!(bar.remove(&[1, 0, 2]), Some(Item::Command(C::Undo)));
    assert!(
        outside(&bar, C::Undo),
        "both copies taken out, and Undo is not outside the bar",
    );
}

#[test]
fn adding_puts_the_command_at_the_end_of_the_selected_group() {
    let mut bar = two_tabs();

    let added = bar.add(Item::Command(Command::DimensionAuto), &[0, 1]);

    assert_eq!(
        places(&bar.items, ""),
        [
            "/A/a1/Undo",
            "/A/a1/Redo",
            "/A/a1/NewSketch",
            "/A/a2/ToolLine",
            "/A/a2/a2x/ToolArc",
            "/A/a2/DimensionAuto",
            "/B/b1/ExportStep",
            "/B/b1/|",
        ],
        "added with the group a2 selected",
    );
    assert_eq!(added, Some(vec![0, 1, 2]));
}

#[test]
fn adding_beside_a_selected_command_puts_it_at_the_end_of_the_group_holding_it() {
    let mut bar = two_tabs();

    let added = bar.add(Item::Command(Command::DimensionAuto), &[0, 0, 1]);

    assert_eq!(
        places(&bar.items, ""),
        [
            "/A/a1/Undo",
            "/A/a1/Redo",
            "/A/a1/NewSketch",
            "/A/a1/DimensionAuto",
            "/A/a2/ToolLine",
            "/A/a2/a2x/ToolArc",
            "/B/b1/ExportStep",
            "/B/b1/|",
        ],
        "added with Redo, in the group a1, selected",
    );
    assert_eq!(added, Some(vec![0, 0, 3]));
}

#[test]
fn adding_with_nothing_selected_puts_it_at_the_end_of_the_first_group() {
    let mut bar = two_tabs();

    let added = bar.add(Item::Command(Command::DimensionAuto), &[]);

    assert_eq!(
        places(&bar.items, ""),
        [
            "/A/a1/Undo",
            "/A/a1/Redo",
            "/A/a1/NewSketch",
            "/A/a2/ToolLine",
            "/A/a2/a2x/ToolArc",
            "/A/DimensionAuto",
            "/B/b1/ExportStep",
            "/B/b1/|",
        ],
        "added with nothing selected",
    );
    assert_eq!(added, Some(vec![0, 2]));
}

#[test]
fn adding_to_a_bar_holding_no_group_is_refused_and_changes_nothing() {
    let bar_of = |items| ToolbarLayout {
        items,
        ..ToolbarLayout::default()
    };
    let mut behind_a_separator = bar_of(vec![Item::Separator, Item::group("G", vec![])]);
    assert_eq!(
        behind_a_separator.add(Item::Command(Command::DimensionAuto), &[]),
        Some(vec![1, 0]),
        "the first group of the bar takes it, wherever that group stands",
    );

    for items in [vec![], vec![Item::Command(Command::Undo), Item::Separator]] {
        let before = bar_of(items);
        let mut bar = before.clone();

        let added = bar.add(Item::Command(Command::DimensionAuto), &[]);

        assert_eq!(added, None, "added to a bar of {:?}", before.items);
        assert_eq!(bar, before, "a bar of {:?} changed", before.items);
    }
}

#[test]
fn a_command_from_the_list_lands_where_it_is_let_go_but_never_at_the_root() {
    let dimension = || Item::Command(Command::DimensionAuto);

    let mut between = two_tabs();
    assert_eq!(
        between.insert(dimension(), Landing::Between(vec![0, 0, 1])),
        Some(vec![0, 0, 1]),
    );
    assert_eq!(
        places(&between.items, ""),
        [
            "/A/a1/Undo",
            "/A/a1/DimensionAuto",
            "/A/a1/Redo",
            "/A/a1/NewSketch",
            "/A/a2/ToolLine",
            "/A/a2/a2x/ToolArc",
            "/B/b1/ExportStep",
            "/B/b1/|",
        ],
        "let go on the line between Undo and Redo",
    );

    let mut onto = two_tabs();
    assert_eq!(
        onto.insert(dimension(), Landing::Onto(vec![1, 0])),
        Some(vec![1, 0, 2]),
    );
    assert_eq!(
        places(&onto.items, ""),
        [
            "/A/a1/Undo",
            "/A/a1/Redo",
            "/A/a1/NewSketch",
            "/A/a2/ToolLine",
            "/A/a2/a2x/ToolArc",
            "/B/b1/ExportStep",
            "/B/b1/|",
            "/B/b1/DimensionAuto",
        ],
        "let go on the group b1",
    );

    for landing in [Landing::Between(vec![0]), Landing::Between(vec![2])] {
        let said = format!("let go {landing:?}, at the root");
        let mut bar = two_tabs();

        let refused = bar.insert(dimension(), landing);

        assert_eq!(refused, None, "{said}, and taken");
        assert_eq!(bar, two_tabs(), "{said}, and the bar changed");
    }
}
