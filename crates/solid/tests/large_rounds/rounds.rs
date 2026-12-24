use std::f64::consts::TAU;

use glam::DVec2;
use larissa_solid::Body;
use larissa_solid::profile::Frame;

use super::WITHIN;
use super::arithmetic::{
    dimpled_dome_top_area, dimpled_dome_volume, dome_cap_area, dome_volume, plate_edge_area,
    plate_volume, ring_of_one_circle_volume, ring_top_area, ring_volume,
};
use super::bodies::{
    Arc, RING_FROM, RING_TO, THICK, dimpled_dome, dome, plate, ring, ring_of_one_circle,
};
use super::kernel::Ray;

/// A body turned from a profile whose one arc is of a circle of any radius, the
/// ray that meets the face the arc lays, and the arithmetic of the volume and of
/// that face's area for a whole turn, of which a part turn is its share.
pub struct Round {
    pub what: &'static str,
    pub body: fn(f64, Frame, f64) -> Body,
    pub ray: Ray,
    pub volume: fn(f64) -> f64,
    pub area: fn(f64) -> f64,
}

fn down(out: f64) -> Ray {
    Ray {
        from: DVec2::new(out, 20.0),
        towards: DVec2::NEG_Y,
    }
}

fn inwards() -> Ray {
    Ray {
        from: DVec2::new(40.0, 0.4 * THICK),
        towards: DVec2::NEG_X,
    }
}

pub fn a_dome() -> Round {
    Round {
        what: "a dome",
        body: dome,
        ray: down(1.0),
        volume: dome_volume,
        area: dome_cap_area,
    }
}

pub fn a_dimpled_dome() -> Round {
    Round {
        what: "a dimpled dome",
        body: dimpled_dome,
        ray: down(1.0),
        volume: dimpled_dome_volume,
        area: dimpled_dome_top_area,
    }
}

pub fn a_crowned_ring() -> Round {
    Round {
        what: "a crowned ring",
        body: |tube, frame, angle| ring(Arc::Crowned, tube, frame, angle),
        ray: down(12.8),
        volume: |tube| ring_volume(Arc::Crowned, tube),
        area: ring_top_area,
    }
}

pub fn a_hollowed_ring() -> Round {
    Round {
        what: "a hollowed ring",
        body: |tube, frame, angle| ring(Arc::Hollowed, tube, frame, angle),
        ray: down(12.8),
        volume: |tube| ring_volume(Arc::Hollowed, tube),
        area: ring_top_area,
    }
}

/// The ring whose top and bottom are arcs of one circle, met from over the
/// widest of the tubes.
pub fn a_ring_of_one_circle() -> Round {
    Round {
        what: "a ring of one circle",
        body: |tube, frame, angle| ring_of_one_circle([RING_FROM, RING_TO], tube, frame, angle),
        ray: Ray {
            from: DVec2::new(12.8, 30_000.0),
            towards: DVec2::NEG_Y,
        },
        volume: |tube| ring_of_one_circle_volume([RING_FROM, RING_TO], tube),
        area: ring_top_area,
    }
}

pub fn a_crowned_plate() -> Round {
    Round {
        what: "a crowned plate",
        body: |tube, frame, angle| plate(Arc::Crowned, tube, frame, angle),
        ray: inwards(),
        volume: |tube| plate_volume(Arc::Crowned, tube),
        area: |tube| plate_edge_area(Arc::Crowned, tube),
    }
}

pub fn a_hollowed_plate() -> Round {
    Round {
        what: "a hollowed plate",
        body: |tube, frame, angle| plate(Arc::Hollowed, tube, frame, angle),
        ray: inwards(),
        volume: |tube| plate_volume(Arc::Hollowed, tube),
        area: |tube| plate_edge_area(Arc::Hollowed, tube),
    }
}

impl Round {
    /// Every volume and every area of the arc's face that is not its
    /// arithmetic's to `WITHIN`, over each tube, turn and place, a line for each.
    pub fn off(&self, tubes: &[f64], turns: &[f64], places: &[(&str, Frame)]) -> Vec<String> {
        let what = self.what;
        let mut wrong = Vec::new();
        for (place, frame) in places {
            for &tube in tubes {
                for &turn in turns {
                    let body = (self.body)(tube, *frame, turn);
                    let share = turn / TAU;
                    let area = self.ray.area_met(&body, *frame, turn / 2.0);
                    for (measure, read, expected) in [
                        ("volume", body.volume(), (self.volume)(tube) * share),
                        ("area", area, (self.area)(tube) * share),
                    ] {
                        let off = (read - expected) / expected;
                        if off.is_nan() || off.abs() > WITHIN {
                            wrong.push(format!(
                                "the {measure} of {what} of radius {tube}, turned by {turn:.4}, \
                                 {place}: {read} for {expected}, {off:+.3e} off"
                            ));
                        }
                    }
                }
            }
        }
        wrong
    }
}
