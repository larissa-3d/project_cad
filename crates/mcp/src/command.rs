//! The one table of the commands: what each is called, what it takes and what
//! carries it out. A tool listed is a tool handled, since both are read here.

use schemars::JsonSchema;
use schemars::generate::SchemaSettings;
use serde::de::{DeserializeOwned, Error};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::{Map, Value};

use crate::part_read::PartRead;
use crate::refusal::Refusal;
use crate::report::Report;
use crate::selection::{self, Selected};
use crate::workplace::{Export, Workplace};

mod arcs;
mod blending_edges;
mod changing_matter;
mod changing_pattern;
mod circles;
mod corner_cuts;
mod corners;
mod cutting;
mod dimensions;
mod drawing;
mod ellipses;
mod erasing;
mod exporting;
mod extruding;
mod history;
mod holding;
mod looking;
mod measuring;
mod mirroring;
mod moving;
mod moving_shapes;
mod part;
mod patterns;
mod points;
mod reading;
mod rectangle;
mod resizing;
mod rules;
mod sections;
mod selecting;
mod sketch;
mod variables;

use arcs::{DrawArc, DrawArcThrough};
use blending_edges::{BlendEdges, ChangeEdgeBlend};
use changing_matter::{ChangeExtrusion, ChangeRevolution};
use changing_pattern::ChangeCircularPattern;
use circles::{DrawCircle, DrawCircleThrough, DrawTangentCircle};
use corner_cuts::{ChangeCornerCut, RemoveCornerCuts, SwapChamferSides};
use corners::{ChamferCorners, FilletCorners};
use cutting::{Split, Trim};
use dimensions::{MoveDimension, SetDimension};
use drawing::DrawLine;
use ellipses::{DrawEllipse, DrawHalfEllipse};
use erasing::Erase;
use exporting::{ExportStep, ExportStl};
use extruding::{Extrude, Revolve};
use history::{CompactHistory, GoBackToStep, Redo, Undo};
use holding::{Hold, Release};
use looking::{LookAtPart, ReadPart};
use measuring::Measure;
use mirroring::Mirror;
use moving::MovePoint;
use moving_shapes::{MoveElements, MoveLine, TurnElements};
use part::{CreatePart, ListParts, MakeImportEditable, OpenPart};
use patterns::{CircularPattern, RectangularPattern};
use points::{DrawPoint, DrawSymmetricLine};
use reading::{DescribeBody, DescribePart, DescribeSketch, DescribeVariables};
use rectangle::DrawRectangle;
use resizing::ResizeCurve;
use rules::{AddRule, MergePoints};
use sections::{ChangeSection, DeleteSection, SaveSection};
use selecting::ReadSelection;
use sketch::StartSketch;
use variables::{DeleteVariable, RenameVariable, SetVariable};

/// Something a model asks, with its arguments: as it gave them, which is how
/// the command is handed to the application, and as they were read.
#[derive(Clone, Debug)]
pub struct Command {
    name: &'static str,
    arguments: Value,
    asked: Box<Asked>,
}

macro_rules! commands {
    ($($name:ident: $asked:ident,)+) => {
        #[derive(Clone, Debug)]
        enum Asked {
            $($asked($asked),)+
        }

        impl Command {
            /// Every command there is, in the order of the table.
            pub fn tools() -> Vec<Tool> {
                vec![$(Tool::taking::<$asked>(stringify!($name)),)+]
            }

            /// The command of that name with these arguments, a JSON object.
            pub fn read(name: &str, arguments: Value) -> Result<Self, Refusal> {
                match name {
                    $(stringify!($name) => Ok(Self {
                        name: stringify!($name),
                        asked: Box::new(Asked::$asked(arguments_of(name, &arguments)?)),
                        arguments,
                    }),)+
                    _ => Err(Refusal::UnknownCommand(name.to_string())),
                }
            }

            pub(crate) fn carried_out(
                self,
                workplace: &mut impl Workplace,
            ) -> Result<Report, Refusal> {
                match *self.asked {
                    $(Asked::$asked(asked) => asked.carried_out(workplace),)+
                }
            }

            /// Whether it neither changes a part nor writes a file.
            pub fn only_looks(&self) -> bool {
                match *self.asked {
                    $(Asked::$asked(_) => $asked::ONLY_LOOKS,)+
                }
            }

            /// Whether it is about the files there are, and so never of the
            /// part on the screen.
            pub(crate) fn is_about_files(&self) -> bool {
                match *self.asked {
                    $(Asked::$asked(_) => $asked::IS_ABOUT_FILES,)+
                }
            }

            /// The file it writes for another program, if it is an export.
            pub(crate) fn exports(&self) -> Option<Export<'_>> {
                match &*self.asked {
                    $(Asked::$asked(asked) => asked.exports(),)+
                }
            }
        }
    };
}

commands! {
    create_part: CreatePart,
    open_part: OpenPart,
    make_import_editable: MakeImportEditable,
    list_parts: ListParts,
    read_part: ReadPart,
    look_at_part: LookAtPart,
    read_selection: ReadSelection,
    describe_part: DescribePart,
    describe_body: DescribeBody,
    measure: Measure,
    start_sketch: StartSketch,
    describe_sketch: DescribeSketch,
    draw_point: DrawPoint,
    draw_line: DrawLine,
    draw_symmetric_line: DrawSymmetricLine,
    draw_rectangle: DrawRectangle,
    draw_circle: DrawCircle,
    draw_circle_through: DrawCircleThrough,
    draw_tangent_circle: DrawTangentCircle,
    draw_arc: DrawArc,
    draw_arc_through: DrawArcThrough,
    draw_ellipse: DrawEllipse,
    draw_half_ellipse: DrawHalfEllipse,
    set_dimension: SetDimension,
    move_dimension: MoveDimension,
    add_rule: AddRule,
    merge_points: MergePoints,
    trim: Trim,
    split: Split,
    fillet_corners: FilletCorners,
    chamfer_corners: ChamferCorners,
    change_corner_cut: ChangeCornerCut,
    remove_corner_cuts: RemoveCornerCuts,
    swap_chamfer_sides: SwapChamferSides,
    mirror: Mirror,
    circular_pattern: CircularPattern,
    rectangular_pattern: RectangularPattern,
    change_circular_pattern: ChangeCircularPattern,
    move_point: MovePoint,
    move_elements: MoveElements,
    move_line: MoveLine,
    turn_elements: TurnElements,
    resize_curve: ResizeCurve,
    erase: Erase,
    extrude: Extrude,
    revolve: Revolve,
    blend_edges: BlendEdges,
    change_extrusion: ChangeExtrusion,
    change_revolution: ChangeRevolution,
    change_edge_blend: ChangeEdgeBlend,
    save_section: SaveSection,
    change_section: ChangeSection,
    delete_section: DeleteSection,
    set_variable: SetVariable,
    rename_variable: RenameVariable,
    delete_variable: DeleteVariable,
    describe_variables: DescribeVariables,
    hold: Hold,
    release: Release,
    undo: Undo,
    redo: Redo,
    go_back_to_step: GoBackToStep,
    compact_history: CompactHistory,
    export_step: ExportStep,
    export_stl: ExportStl,
}

/// A command as a model is told of it.
#[derive(Clone, Debug, PartialEq)]
pub struct Tool {
    pub name: &'static str,
    pub description: String,
    pub input_schema: Map<String, Value>,
}

impl Command {
    /// Whether it changes the part it is given for: one that only looks does
    /// not, nor does an export.
    pub fn changes_the_part(&self) -> bool {
        !self.only_looks() && !self.is_about_files() && self.exports().is_none()
    }

    /// Whether it asks for a hold, by names that may be old.
    pub(crate) fn takes_a_hold(&self) -> bool {
        matches!(*self.asked, Asked::Hold(_))
    }

    pub(crate) fn releases(&self) -> bool {
        matches!(*self.asked, Asked::Release(_))
    }

    pub(crate) fn takes_what_is_selected(&self) -> bool {
        selection::is_named_in(&self.arguments)
    }

    /// The same command, `selected` replaced by the names of what is.
    pub(crate) fn naming(self, selected: &Selected, part: &PartRead<'_>) -> Result<Self, Refusal> {
        match self.takes_what_is_selected() {
            true => Self::read(
                self.name,
                selection::named_in(&self.arguments, selected, part)?,
            ),
            false => Ok(self),
        }
    }
}

#[derive(Serialize)]
struct Written<'a> {
    name: &'a str,
    arguments: &'a Value,
}

#[derive(Deserialize)]
struct Heard {
    name: String,
    arguments: Value,
}

impl Serialize for Command {
    fn serialize<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        let Self {
            name, arguments, ..
        } = self;
        Written { name, arguments }.serialize(to)
    }
}

impl<'de> Deserialize<'de> for Command {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        let Heard { name, arguments } = Heard::deserialize(from)?;
        Self::read(&name, arguments).map_err(D::Error::custom)
    }
}

/// What the arguments of a command do once read. A command is taken for one
/// that changes the part unless it says otherwise.
trait Carried {
    const ONLY_LOOKS: bool = false;
    const IS_ABOUT_FILES: bool = false;

    fn carried_out(self, workplace: &mut impl Workplace) -> Result<Report, Refusal>;

    fn exports(&self) -> Option<Export<'_>> {
        None
    }
}

impl Tool {
    /// The description is the `///` of the arguments' struct, and each field's
    /// is its own.
    fn taking<A: JsonSchema>(name: &'static str) -> Self {
        let schema = SchemaSettings::draft2020_12()
            .with(|settings| settings.inline_subschemas = true)
            .into_generator()
            .into_root_schema_for::<A>();
        let mut input_schema = match schema.to_value() {
            Value::Object(object) => object,
            _ => Map::new(),
        };
        input_schema.remove("title");
        let description = match input_schema.remove("description") {
            Some(Value::String(said)) => said,
            _ => String::new(),
        };
        Self {
            name,
            description,
            input_schema,
        }
    }
}

fn arguments_of<A: DeserializeOwned>(name: &str, arguments: &Value) -> Result<A, Refusal> {
    A::deserialize(arguments).map_err(|error| {
        let reason = error.to_string();
        // Of a value that may be of several kinds, serde names the Rust type.
        match reason.contains("untagged") {
            true => Refusal::NoSuchKind(name.to_string()),
            false => Refusal::Arguments {
                command: name.to_string(),
                reason,
            },
        }
    })
}
