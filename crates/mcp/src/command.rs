//! The one table of the commands: what each is called, what it takes and what
//! carries it out. A tool listed is a tool handled, since both are read here.

use larissa_part::Files;
use schemars::JsonSchema;
use schemars::generate::SchemaSettings;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

use crate::refusal::Refusal;
use crate::report::Report;
use crate::session::Session;

mod drawing;
mod history;
mod part;
mod sketch;

use drawing::DrawLine;
use history::{Redo, Undo};
use part::{CreatePart, OpenPart};
use sketch::StartSketch;

macro_rules! commands {
    ($($name:ident: $asked:ident,)+) => {
        /// Something a model asks, with its arguments.
        #[derive(Clone, Debug)]
        pub enum Command {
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
                    $(stringify!($name) => arguments_of(name, arguments).map(Self::$asked),)+
                    _ => Err(Refusal::UnknownCommand(name.to_string())),
                }
            }

            pub(crate) fn carried_out<F: Files>(
                self,
                session: &mut Session<F>,
            ) -> Result<Report, Refusal> {
                match self {
                    $(Self::$asked(asked) => asked.carried_out(session),)+
                }
            }
        }
    };
}

commands! {
    create_part: CreatePart,
    open_part: OpenPart,
    start_sketch: StartSketch,
    draw_line: DrawLine,
    undo: Undo,
    redo: Redo,
}

/// A command as a model is told of it.
#[derive(Clone, Debug, PartialEq)]
pub struct Tool {
    pub name: &'static str,
    pub description: String,
    pub input_schema: Map<String, Value>,
}

/// What the arguments of a command do once read.
trait Carried {
    fn carried_out<F: Files>(self, session: &mut Session<F>) -> Result<Report, Refusal>;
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

fn arguments_of<A: DeserializeOwned>(name: &str, arguments: Value) -> Result<A, Refusal> {
    serde_json::from_value(arguments).map_err(|reason| Refusal::Arguments {
        command: name.to_string(),
        reason: reason.to_string(),
    })
}
