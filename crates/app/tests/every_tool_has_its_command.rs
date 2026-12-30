//! Everything the application does to a part, a model can do: no command of the
//! application and no operation of a part goes without an answer here. The two
//! tables below are exhaustive and hold no wildcard, so that a tool or an
//! operation added to the application does not compile until someone writes
//! which command of the model does it, or why none has to.
//!
//! It is the fourth criterion of #1367, transcribed in `serving_a_model.rs`.
//!
//! - every command named is one the model has, and takes the word named with it
//!   — `every_command_named_is_one_a_model_has`
//! - every command the model has answers something of the application, or is in
//!   the short list of those that read or look after files —
//!   `every_command_of_a_model_is_accounted_for`
//! - a reason is written wherever no command is —
//!   `what_has_no_command_says_why`
//!
//! What a hand does that is neither of the two enums, and what a model has for
//! it:
//! - a line of the history clicked: `go_back_to_step`; a section dragged or
//!   typed in its panel: `change_section`; a variable written in its panel:
//!   `set_variable`
//! - a part renamed, moved to another folder or thrown away, a folder made or
//!   renamed, in the library's column: nothing, on purpose. It is the user's
//!   files that are looked after there, not a part that is built
//! - a step put in the middle of the history, while the part is read back to an
//!   earlier step (`PartDocument::insert_after`): `hold`, then the command that
//!   makes the step
//! - a volume or a section shown, seen through or hidden, the matter in front
//!   of a sketch, the camera: nothing, being ways to look
//! - several things selected before an action: nothing, a command naming what it
//!   takes. `SelectAll` is the one of them that is a command of the application
//!
//! Closes #1445.
//! - No button, link, command or shortcut of the application offers to compact
//!   the history, and no sentence speaks of it —
//!   `nothing_offers_to_compact_the_history`: read on the commands, which are
//!   what the ribbon, the toolbar and the shortcuts offer; the link under the
//!   history went with its code and its sentences
//! - A model has no `compact_history` among its tools —
//!   `nothing_offers_to_compact_the_history`
//! - No code or test of compacting is left, and the documents no longer
//!   describe it as something the software does — no test: what is not there is
//!   read in the diff
//! - The tests that used compacting to check something else still check that
//!   other thing — no test: they are those tests, read in the diff

use std::collections::BTreeSet;

use larissa_mcp::{Command as OfAModel, Tool};
use larissa_part::Operation;
use larissa_prefs::Command;

/// What a model has for something the application does.
enum Answer {
    /// Each of these commands does it, or its part of it; the word after the
    /// name is the argument, or the value of one, that asks for it.
    By(&'static [(&'static str, &'static str)]),
    /// None has to: it shows, opens or chooses, and leaves the part alone.
    Nothing(&'static str),
}

use Answer::{By, Nothing};

const SHOWS: &str = "it changes what is seen, not the part";
const WINDOW: &str = "it is the window's";

/// One table, read twice: as a match the compiler holds to every variant, and
/// as the list of its answers, an operation having no list of its variants.
macro_rules! answered {
    ($answer:ident, $table:ident, $of:ty, {$($variant:pat => $said:expr,)+}) => {
        #[deny(unreachable_patterns)]
        fn $answer(asked: &$of) -> Answer {
            match asked {
                $($variant => $said,)+
            }
        }

        fn $table() -> Vec<(&'static str, Answer)> {
            vec![$((stringify!($variant), $said),)+]
        }
    };
}

answered!(for_a_command, the_commands, Command, {
    Command::NewSketch => By(&[
        ("start_sketch", "plane"), ("start_sketch", "face"), ("start_sketch", "section"),
    ]),
    Command::FinishSketch => Nothing("no sketch stays open: a command names the one it draws in"),
    Command::Reframe => Nothing(SHOWS),
    Command::OriginView => Nothing(SHOWS),
    Command::NextMatterInFront => Nothing(SHOWS),
    Command::SectionView => By(&[("save_section", "plane"), ("save_section", "face")]),
    Command::Undo => By(&[("undo", "times")]),
    Command::Redo => By(&[("redo", "")]),
    Command::SelectAll => Nothing("nothing is selected: a command names what it takes"),
    Command::ToolSelect => By(&[
        ("move_point", "to"), ("move_elements", "by"), ("move_line", "by"),
        ("turn_elements", "angle"), ("resize_curve", "reach"), ("move_dimension", "at"),
        ("erase", "of"),
    ]),
    Command::ToolLine => By(&[("draw_line", "from")]),
    Command::ToolLineSymmetric => By(&[("draw_symmetric_line", "middle")]),
    Command::ToolRectangle => By(&[("draw_rectangle", "opposite")]),
    Command::ToolCircle => By(&[("draw_circle", "radius")]),
    Command::ToolArc => By(&[("draw_arc", "center")]),
    Command::ToolEllipse => By(&[("draw_ellipse", "center")]),
    Command::ToolPoint => By(&[("draw_point", "at")]),
    Command::ToolDimension => By(&[("set_dimension", "value")]),
    Command::ToolMeasure => By(&[("measure", "of"), ("measure", "inside")]),
    Command::ToolTrim => By(&[("trim", "at")]),
    Command::ToolSplit => By(&[("split", "at")]),
    Command::ToolChamfer => By(&[("chamfer_corners", "corners"), ("blend_edges", "chamfer")]),
    Command::ToolFillet => By(&[("fillet_corners", "corners"), ("blend_edges", "fillet")]),
    Command::ToolMirror => By(&[("mirror", "axis")]),
    Command::ToolCircularPattern => By(&[("circular_pattern", "centre")]),
    Command::ToolRectangularPattern => By(&[("rectangular_pattern", "across")]),
    Command::ToggleConstruction => By(&[
        ("draw_line", "construction"),
        ("draw_symmetric_line", "construction"), ("draw_rectangle", "construction"),
        ("draw_circle", "construction"), ("draw_circle_through", "construction"),
        ("draw_tangent_circle", "construction"), ("draw_arc", "construction"),
        ("draw_arc_through", "construction"), ("draw_ellipse", "construction"),
        ("draw_half_ellipse", "construction"), ("fillet_corners", "construction"),
        ("chamfer_corners", "construction"), ("change_corner_cut", "construction"),
    ]),
    Command::SwapChamferSides => By(&[("swap_chamfer_sides", "cut")]),
    Command::CircleCenter => By(&[("draw_circle", "center")]),
    Command::CircleTwoPoints => By(&[("draw_circle_through", "points")]),
    Command::CircleThreePoints => By(&[("draw_circle_through", "points")]),
    Command::CircleTwoTangents => By(&[("draw_tangent_circle", "near")]),
    Command::CircleThreeTangents => By(&[("draw_tangent_circle", "tangent_to")]),
    Command::ArcByCenter => By(&[("draw_arc", "center")]),
    Command::ArcByEnds => By(&[("draw_arc_through", "through")]),
    Command::EllipseByCentre => By(&[("draw_ellipse", "center")]),
    Command::EllipseByEnds => By(&[("draw_half_ellipse", "rise")]),
    Command::ChamferEqual => By(&[("chamfer_corners", "distance")]),
    Command::ChamferAngled => By(&[("chamfer_corners", "along"), ("chamfer_corners", "angle")]),
    Command::ChamferSided => By(&[
        ("chamfer_corners", "first_distance"), ("chamfer_corners", "second_distance"),
    ]),
    Command::DimensionAuto => By(&[("set_dimension", "kind")]),
    Command::DimensionPointToPoint => By(&[
        ("set_dimension", "distance"), ("set_dimension", "projected_distance"),
    ]),
    Command::DimensionLength => By(&[("set_dimension", "length")]),
    Command::DimensionAngle => By(&[("set_dimension", "angle"), ("set_dimension", "sweep")]),
    Command::DimensionRadius => By(&[("set_dimension", "radius"), ("set_dimension", "diameter")]),
    Command::RulePerpendicular => By(&[("add_rule", "perpendicular")]),
    Command::RuleParallel => By(&[("add_rule", "parallel")]),
    Command::RuleEqual => By(&[("add_rule", "equal")]),
    Command::RuleCoincident => By(&[("add_rule", "coincident")]),
    Command::RuleCollinear => By(&[("add_rule", "collinear")]),
    Command::RuleTangent => By(&[("add_rule", "tangent")]),
    Command::RuleMidpoint => By(&[("add_rule", "midpoint")]),
    Command::RuleFixed => By(&[("add_rule", "fixed")]),
    Command::RuleConcentric => By(&[("add_rule", "concentric")]),
    Command::ExtrusionAdd => By(&[("extrude", "add"), ("revolve", "add")]),
    Command::ExtrusionCut => By(&[("extrude", "cut"), ("revolve", "cut")]),
    Command::ExtrusionStraight => By(&[("extrude", "distance")]),
    Command::ExtrusionRevolution => By(&[("revolve", "axis")]),
    Command::ExtrusionApply => By(&[
        ("extrude", "areas"), ("revolve", "areas"), ("change_extrusion", "step"),
        ("change_revolution", "step"),
    ]),
    Command::ExtrusionCancel => Nothing("a command acts at once: nothing waits to be cancelled"),
    Command::BlendApply => By(&[("blend_edges", "edges"), ("change_edge_blend", "step")]),
    Command::ExportStlCoarse => By(&[("export_stl", "coarse")]),
    Command::ExportStlNormal => By(&[("export_stl", "normal")]),
    Command::ExportStlFine => By(&[("export_stl", "fine")]),
    Command::ExportStep => By(&[("export_step", "path")]),
    Command::ToggleHistory => Nothing(WINDOW),
    Command::ToggleToolbarDocked => Nothing(WINDOW),
    Command::OpenSettings => Nothing(WINDOW),
    Command::BackToMenu => Nothing(WINDOW),
});

answered!(for_an_operation, the_operations, Operation, {
    Operation::Gesture(_) => Nothing("it holds others of this table, done as one"),
    Operation::Variable(_) => By(&[
        ("set_variable", "value"), ("rename_variable", "new_name"), ("delete_variable", "name"),
    ]),
    Operation::Import(_) => By(&[("make_import_editable", "path")]),
    Operation::CreateSketch { .. } => By(&[("start_sketch", "plane"), ("start_sketch", "face")]),
    Operation::AddPoint { .. } => By(&[("draw_point", "at")]),
    Operation::AddSegment { .. } => By(&[("draw_line", "to")]),
    Operation::AddSymmetricSegment { .. } => By(&[("draw_symmetric_line", "end")]),
    Operation::AddRectangle { .. } => By(&[("draw_rectangle", "corner")]),
    Operation::AddCircle { .. } => By(&[
        ("draw_circle", "center"), ("draw_circle_through", "points"),
        ("draw_tangent_circle", "tangent_to"),
    ]),
    Operation::AddArc { .. } => By(&[("draw_arc", "start"), ("draw_arc_through", "through")]),
    Operation::AddEllipse { .. } => By(&[
        ("draw_ellipse", "first_end"), ("draw_half_ellipse", "first_from"),
    ]),
    Operation::MovePoint { .. } => By(&[("move_point", "let_go")]),
    Operation::ResizeCircle { .. } => By(&[("resize_curve", "curve")]),
    Operation::ResizeArc { .. } => By(&[("resize_curve", "curve")]),
    Operation::ResizeEllipse(_) => By(&[("resize_curve", "curve")]),
    Operation::MoveMany { .. } => By(&[("move_elements", "elements")]),
    Operation::MoveSegment { .. } => By(&[("move_line", "line")]),
    Operation::TurnShape { .. } => By(&[("turn_elements", "about")]),
    Operation::MoveDimension { .. } => By(&[("move_dimension", "dimension")]),
    Operation::SetDimension { .. } => By(&[("set_dimension", "at")]),
    Operation::Extrude { .. } => By(&[("extrude", "areas")]),
    Operation::MergePoints { .. } => By(&[("merge_points", "kept")]),
    Operation::Constrain { .. } => By(&[("add_rule", "rule")]),
    Operation::EraseMany { .. } => By(&[("erase", "of")]),
    Operation::Trim { .. } => By(&[("trim", "of")]),
    Operation::TrimArc { .. } => By(&[("trim", "of")]),
    Operation::TrimCircle { .. } => By(&[("trim", "of")]),
    Operation::TrimEllipse { .. } => By(&[("trim", "of")]),
    Operation::Split { .. } => By(&[("split", "at")]),
    Operation::Chamfer { .. } => By(&[("chamfer_corners", "corners")]),
    Operation::Mirror { .. } => Nothing("only a part saved before #320 holds one: none is laid"),
    Operation::HeldMirror(_) => By(&[("mirror", "elements")]),
    Operation::CircularPattern { .. } => By(&[("circular_pattern", "count")]),
    Operation::RectangularPattern { .. } => By(&[("rectangular_pattern", "along")]),
    Operation::Fillet { .. } => By(&[("fillet_corners", "radius")]),
    Operation::Revolve { .. } => By(&[("revolve", "angle")]),
    Operation::Blend { .. } => By(&[("blend_edges", "shape")]),
    Operation::CutChange(_) => By(&[
        ("change_corner_cut", "radius"), ("change_corner_cut", "distance"),
        ("remove_corner_cuts", "cuts"), ("swap_chamfer_sides", "cut"),
    ]),
    Operation::PatternChange(_) => By(&[("change_circular_pattern", "elements")]),
    Operation::EditMatter { .. } => By(&[
        ("change_extrusion", "distance"), ("change_revolution", "angle"),
        ("change_edge_blend", "size"),
    ]),
    Operation::SaveSection(_) => By(&[("save_section", "tilt_about_x")]),
    Operation::EditSection { .. } => By(&[("change_section", "distance")]),
    Operation::DeleteSection { .. } => By(&[("delete_section", "leave_sketches")]),
    Operation::CreateSketchOnSection { .. } => By(&[("start_sketch", "section")]),
});

/// The commands of a model that answer neither table, and what they are for.
const BESIDES: [(&str, &str); 13] = [
    ("create_part", "the start screen's « Créer »"),
    ("open_part", "the library's column, and « Importer »"),
    ("list_parts", "the library's column, read"),
    ("describe_part", "the Part panel and the history, read"),
    ("describe_body", "the view, read"),
    ("describe_sketch", "the view, read"),
    ("describe_variables", "the Variables panel, read"),
    (
        "read_part",
        "the Part panel, the history and the view, read",
    ),
    ("look_at_part", "the view, seen"),
    ("read_selection", "what the user selected, read"),
    ("go_back_to_step", "a click on a line of the history"),
    (
        "hold",
        "a click on a step of the step reader, to work there",
    ),
    ("release", "the step reader brought back to the end"),
];

fn both_tables() -> Vec<(&'static str, Answer)> {
    the_commands().into_iter().chain(the_operations()).collect()
}

/// Whether the command takes that argument, or that value of one.
fn takes(tool: &Tool, word: &str) -> bool {
    fn holds(schema: &serde_json::Value, word: &str) -> bool {
        match schema {
            serde_json::Value::Object(fields) => fields.iter().any(|(key, under)| {
                (key == "properties" && under.get(word).is_some())
                    || (key == "const" && under == word)
                    || holds(under, word)
            }),
            serde_json::Value::Array(items) => {
                items.iter().any(|item| item == word || holds(item, word))
            }
            _ => false,
        }
    }
    word.is_empty() || tool.input_schema.values().any(|under| holds(under, word)) || {
        let properties = tool.input_schema.get("properties");
        properties.is_some_and(|named| named.get(word).is_some())
    }
}

#[test]
fn every_command_named_is_one_a_model_has() {
    let tools = OfAModel::tools();
    let mut missing = BTreeSet::new();
    for (asked, answer) in both_tables() {
        let By(commands) = answer else { continue };
        assert!(!commands.is_empty(), "{asked} is answered by nothing");
        for (name, word) in commands {
            match tools.iter().find(|tool| tool.name == *name) {
                None => missing.insert(format!("{asked}: no command {name}")),
                Some(tool) if !takes(tool, word) => {
                    missing.insert(format!("{asked}: {name} takes no {word}"))
                }
                Some(_) => false,
            };
        }
    }
    let missing: Vec<String> = missing.into_iter().collect();
    assert!(missing.is_empty(), "{}", missing.join("\n"));
}

#[test]
fn every_command_of_a_model_is_accounted_for() {
    let named: BTreeSet<&str> = both_tables()
        .iter()
        .flat_map(|(_, answer)| match answer {
            By(commands) => commands.iter().map(|(name, _)| *name).collect(),
            Nothing(_) => Vec::new(),
        })
        .collect();
    let besides: BTreeSet<&str> = BESIDES.iter().map(|(name, _)| *name).collect();
    let tools: BTreeSet<&str> = OfAModel::tools().iter().map(|tool| tool.name).collect();
    assert!(
        named.is_disjoint(&besides),
        "said to answer nothing, and named: {:?}",
        named.intersection(&besides).collect::<Vec<_>>()
    );
    let accounted: BTreeSet<&str> = named.union(&besides).copied().collect();
    let unaccounted: Vec<_> = tools.difference(&accounted).collect();
    let not_there: Vec<_> = accounted.difference(&tools).collect();
    assert!(
        unaccounted.is_empty() && not_there.is_empty(),
        "answering nothing said here: {unaccounted:?}; said here and no command: {not_there:?}"
    );
}

#[test]
fn nothing_offers_to_compact_the_history() {
    let of_the_application = Command::ALL.iter().map(|command| format!("{command:?}"));
    let of_a_model = OfAModel::tools()
        .into_iter()
        .map(|tool| format!("{}: {}", tool.name, tool.description));
    let offering: Vec<String> = of_the_application
        .chain(of_a_model)
        .filter(|said| said.to_lowercase().contains("compact"))
        .collect();
    assert!(offering.is_empty(), "{offering:?}");
}

#[test]
fn what_has_no_command_says_why() {
    let reasons = Command::ALL
        .iter()
        .map(for_a_command)
        .chain([for_an_operation(&Operation::Gesture(Vec::new()))])
        .chain(both_tables().into_iter().map(|(_, answer)| answer));
    for answer in reasons {
        if let Nothing(why) = answer {
            assert!(why.split_whitespace().count() > 3, "no reason: {why:?}");
        }
    }
}
