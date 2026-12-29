//! What the one who draws is asked for, noted as it is asked: how much matter
//! the part it is lent holds, which names it is to write and which sketches it
//! is to draw.

use std::sync::{Arc, Mutex};

use larissa_mcp::{Asked, NoPicture, Pictures, Taken};
use larissa_part::{PartDocument, Picture};

use super::Drawer;

#[derive(Clone, Debug)]
pub struct Order {
    pub volume: f64,
    pub names: Vec<String>,
    pub sketches: Vec<usize>,
}

pub type Orders = Arc<Mutex<Vec<Order>>>;

pub struct Noting {
    pub drawer: Drawer,
    pub orders: Orders,
}

impl Pictures for Noting {
    fn take(&mut self, asked: &Asked<'_>) -> Result<Vec<Taken>, NoPicture> {
        self.orders.lock().expect("the orders").push(Order {
            volume: asked.part.body().volume() * asked.part.scale().powi(3),
            names: asked.names.iter().map(|named| named.name.clone()).collect(),
            sketches: asked.sketches.clone(),
        });
        self.drawer.take(asked)
    }

    fn thumbnail(&mut self, part: &PartDocument) -> Option<Picture> {
        self.drawer.thumbnail(part)
    }
}
