//! A part with steps to hold, and what the screen reads of a hold.

use std::path::PathBuf;
use std::sync::mpsc;
use std::thread;

use egui::accesskit::Role;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use glam::{DVec2, DVec3};
use larissa_app::adapters::local_socket::TheApplication;
use larissa_app::app::this_version;
use larissa_mcp::{Answer, Question, RunningApplication as _};
use larissa_part::history::{ExtrusionMode, PointRef, SectionAsked, SideDrawing};
use larissa_part::{Operation, PartDocument, VariableChange};
use larissa_sketch::{Element, SegmentId, WorkPlane};
use serde_json::{Value, json};

use super::{AModel, BLOCK, frames_until, open_on, reached};
use crate::driver::{self, App};
use crate::meeting::Meeting;

/// The lines of the history of `the_part`.
pub const LINES: [&str; 9] = [
    "1. Nouvelle variable depth",
    "2. Esquisse 1",
    "3. Rectangle",
    "4. Extrusion 1",
    "5. Esquisse 2",
    "6. Rectangle",
    "7. Extrusion 2",
    "8. Esquisse 3",
    "9. Trait",
];

pub const TAKE_BACK: &str = "Reprendre";
pub const STOP: &str = "Arrêter";
pub const AT_WORK: &str = "Un modèle travaille sur cette pièce";

/// Said by the pill before the name of what is held.
pub const HOLDS: &str = "Un modèle travaille sur ";

/// The quiet word of a line or a row that is held.
const KEPT: &str = "réservé";

/// What a gesture refused by a hold says.
pub fn held_off(what: &str) -> String {
    format!("Le modèle travaille sur {what}")
}

/// All of it made by hand: the block as high as `depth`, 40; a post beside it,
/// raised 10; and a line alone in sketch 3, on XZ, as wide as what is drawn there.
pub fn the_part() -> PartDocument {
    let made = "2026-12-29T08:00:00Z".parse().expect("a date");
    let mut part = PartDocument::new("Bloc", made);
    let change = VariableChange::Added {
        name: "depth".to_string(),
        formula: BLOCK.z.into(),
    };
    part.change_variable(change).expect("nothing to refuse");
    let depth = part.variables().read("depth").expect("it reads");
    a_box(&mut part, 0, (DVec2::ZERO, BLOCK.truncate()), depth);
    let post = (DVec2::new(140.0, 0.0), DVec2::new(180.0, 30.0));
    a_box(&mut part, 1, post, 10.0.into());
    part.apply(Operation::CreateSketch {
        plane: WorkPlane::XZ,
        on: None,
    });
    part.apply(Operation::AddSegment {
        sketch: 2,
        start: PointRef::New(DVec2::new(-150.0, -20.0)),
        end: PointRef::New(DVec2::new(150.0, -20.0)),
        construction: false,
    });
    part
}

fn a_box(
    part: &mut PartDocument,
    sketch: usize,
    (low, high): (DVec2, DVec2),
    distance: larissa_part::Formula,
) {
    part.apply(Operation::CreateSketch {
        plane: WorkPlane::XY,
        on: None,
    });
    part.apply(Operation::AddRectangle {
        sketch,
        corner: PointRef::New(low),
        opposite: PointRef::New(high),
        construction: false,
    });
    let areas = part.areas_at(sketch, &[(low + high) / 2.0]);
    part.apply(Operation::Extrude {
        sketch,
        areas,
        distance,
        mode: ExtrusionMode::Add,
    });
}

/// The same with « Coupe 1 » kept, its eye shut.
pub fn the_part_with_a_section() -> PartDocument {
    let mut part = the_part();
    part.apply(Operation::SaveSection(SectionAsked {
        plane: WorkPlane::XZ,
        on: None,
        offset: -30.0,
        behind: SideDrawing::SeeThrough,
        in_front: SideDrawing::Opaque,
        tilt_about_u_degrees: 0.0,
        tilt_about_v_degrees: 0.0,
        pivot: DVec3::ZERO,
    }));
    part.set_section_choice(0, Some(false));
    part
}

/// The same with a side of the post's sketch erased: « Extrusion 2 » stands on
/// nothing, and its alert is the one way there is to reopen an extrusion.
pub fn the_part_with_a_post_lost() -> PartDocument {
    let mut part = the_part_with_a_section();
    part.apply(Operation::EraseMany {
        sketch: 1,
        elements: vec![Element::Segment(SegmentId(0))],
        dimensions: Vec::new(),
        constraints: Vec::new(),
    });
    part
}

pub fn reopen_the_lost_post(app: &mut App) {
    driver::click_the_button(app, "1 alerte");
    driver::click_the_button(app, "Modifier");
}

pub fn a_model_on(test: &str, at: &Meeting, part: PartDocument) -> (App, AModel) {
    let mut app = reached(open_on(test, part), at);
    let model = AModel::at_work_on_the_screen(&mut app, at);
    (app, model)
}

/// `the_part` open, and a model that holds that step of it.
pub fn a_model_holding(test: &str, at: &Meeting, step: &str) -> (App, AModel) {
    let (mut app, model) = a_model_on(test, at, the_part());
    model.done(&mut app, "hold", json!({ "step": step }));
    (app, model)
}

pub fn a_circle_in(sketch: u32) -> Value {
    json!({"sketch": sketch, "center": {"x": 300.0, "y": 300.0}, "radius": 5.0})
}

/// The application closed and started again, « Bloc » open on it.
pub fn started_again_on_the_part(app: App, test: &str, at: &Meeting) -> App {
    drop(app);
    let mut app = reached(driver::open_again(test), at);
    driver::open_the_recent_part(&mut app, "Bloc");
    app
}

/// What a server says to the application and hears back, with no session behind
/// it: what one that lost an answer goes on saying is said here.
pub struct AServer(Option<TheApplication>);

impl AServer {
    pub fn beside(at: &Meeting) -> Self {
        Self(Some(TheApplication::at(&at.address())))
    }

    /// The part on the screen, as the application says where it is.
    pub fn the_part_shown(&mut self, app: &mut App) -> PathBuf {
        let question = json!({"open": {"version": this_version(), "stopped": false}});
        match self.asks(app, question) {
            Answer::Open {
                part: Some(part), ..
            } => part.path,
            answer => panic!("no part is shown: {answer:?}"),
        }
    }

    /// The answer to that command, as it goes on the wire, `session` being what
    /// the session says of itself with it.
    pub fn gives(
        &mut self,
        app: &mut App,
        (name, arguments): (&str, Value),
        session: Value,
    ) -> Value {
        let mut said = session;
        said["path"] = json!(self.the_part_shown(app));
        said["command"] = json!({"name": name, "arguments": arguments});
        serde_json::to_value(self.asks(app, json!({ "do": said }))).expect("it is written")
    }

    pub fn asks(&mut self, app: &mut App, question: Value) -> Answer {
        let what = format!("the answer to {question}");
        let question: Question = serde_json::from_value(question).expect("it is read");
        let mut way = self.0.take().expect("the way was given back");
        let (sender, answered) = mpsc::channel();
        thread::spawn(move || {
            let answer = way.ask(&question, &|| false);
            let _ = sender.send((way, answer));
        });
        let (way, answer) = frames_until(app, &what, |_| answered.try_recv().ok());
        self.0 = Some(way);
        answer.unwrap_or_else(|none| panic!("{what}: {none:?}"))
    }
}

/// Every text and every button that stands over the view, wholly or in part.
pub fn over_the_view(app: &App) -> Vec<(String, egui::Rect)> {
    let mut over = texts(app);
    over.retain(|(text, at)| {
        let view = driver::canvas(app);
        !text.is_empty() && at.is_positive() && view.contains(at.center())
    });
    over
}

fn texts(app: &App) -> Vec<(String, egui::Rect)> {
    app.get_all_by(|_| true)
        .filter(|node| node.accesskit_node().role() != Role::TextRun)
        .filter_map(|node| {
            let read = node.accesskit_node();
            let text = read.label().or_else(|| read.value())?;
            Some((text, node.rect()))
        })
        .collect()
}

/// What the pill says is held, one a model, from the top.
pub fn held(app: &App) -> Vec<String> {
    let mut said: Vec<(String, egui::Rect)> = texts(app)
        .into_iter()
        .filter(|(text, _)| text != AT_WORK)
        .filter_map(|(text, at)| Some((text.strip_prefix(HOLDS)?.to_string(), at)))
        .collect();
    said.sort_by(|(_, one), (_, other)| {
        (one.top(), one.left())
            .partial_cmp(&(other.top(), other.left()))
            .expect("a place on the screen")
    });
    said.into_iter().map(|(what, _)| what).collect()
}

/// Clicks the « Reprendre » that stands closest to the name of what is held.
pub fn take_back(app: &mut App, what: &str) {
    let said = format!("{HOLDS}{what}");
    let near = driver::where_it_reads(app, &said)
        .unwrap_or_else(|| panic!("« {said} » is not read: {:?}", driver::said(app)));
    click_near(app, near, TAKE_BACK);
}

pub fn click_near(app: &mut App, near: egui::Rect, button: &str) {
    let at = app
        .query_all_by_role(Role::Button)
        .filter(|node| node.accesskit_node().label().as_deref() == Some(button))
        .map(|node| node.rect().center())
        .min_by(|one, other| {
            let away = |at: &egui::Pos2| near.distance_sq_to_pos(*at);
            away(one).total_cmp(&away(other))
        })
        .unwrap_or_else(|| panic!("no « {button} »: {:?}", driver::on_screen(app)));
    driver::click_at(app, at);
}

/// Of the lines of the history, those that read that they are held.
pub fn lines_held(app: &App) -> Vec<String> {
    let mut lines = driver::steps(app);
    lines.retain(|line| is_marked(app, line));
    lines
}

/// Whether the row of that name, in the tree or in the history, reads that it
/// is held.
pub fn is_marked(app: &App, row: &str) -> bool {
    let at = driver::the_row(app, row)
        .unwrap_or_else(|| panic!("no row « {row} »: {:?}", driver::on_screen(app)))
        .rect();
    texts(app).iter().any(|(text, mark)| {
        text != row
            && text.contains(KEPT)
            && at.y_range().contains(mark.center().y)
            && driver::stands_beside_the_view(app, *mark)
    })
}

/// Unfolded, the history leaves the tree room for its first rows alone: a click
/// on one further down lands elsewhere.
pub fn fold_the_history(app: &mut App) {
    if !driver::steps(app).is_empty() {
        driver::press(app, egui::Key::H);
    }
    assert!(driver::steps(app).is_empty(), "H did not fold the history");
}

pub fn double_click_the_row(app: &mut App, row: &str) {
    fold_the_history(app);
    driver::double_click(app, row);
}

/// Whether a double-click on that sketch opens it, which is then finished. The
/// history is left unfolded.
pub fn is_the_user_s(app: &mut App, sketch: &str) -> bool {
    double_click_the_row(app, sketch);
    let is_open = driver::a_sketch_is_open(app);
    if is_open {
        driver::finish_the_sketch(app);
    }
    driver::open_the_history(app);
    is_open
}

pub fn working_at(report: &Value) -> Option<&str> {
    report["working_at"].as_str()
}
