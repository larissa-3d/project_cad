//! Three parts whose corners stand a hair off their edges, as another CAD
//! program writes them, the matter each encloses worked out from its shape,
//! and the tools it is cut by and joined to, each with what it takes out of
//! the part. Numbers and text alone, so that the kernel's own tests hold it
//! to the same parts as those of the body the application computes with.

use std::f64::consts::PI;

use super::hand_written::{bar_with_a_round, past_the_flanks, plate_with_two_rounds};

/// How close two volumes worked out apart are to come: far above the rounding
/// of a sum of tens of thousands of mm³, and a sixth of what the least a
/// corner is moved here changes.
const WITHIN: f64 = 1e-6;

pub enum Tool {
    /// A round post standing upright.
    Post {
        at: [f64; 2],
        radius: f64,
        low: f64,
        high: f64,
    },
    Block {
        low: [f64; 3],
        high: [f64; 3],
    },
}

impl Tool {
    fn volume(&self) -> f64 {
        match self {
            Tool::Post {
                radius, low, high, ..
            } => PI * radius * radius * (high - low),
            Tool::Block { low, high } => (low.iter().zip(high))
                .map(|(low, high)| high - low)
                .product(),
        }
    }
}

/// A tool, and how much of it stands inside the part.
pub struct Step {
    pub what: &'static str,
    pub tool: Tool,
    takes: f64,
}

pub struct Part {
    pub what: String,
    pub text: String,
    volume: f64,
    /// How much matter may be gained or lost by taking a corner, an edge or a
    /// wall where one of its curves says rather than where another does.
    loose: f64,
}

impl Part {
    /// Holds the volume of the part opened, cut by the tool of `step` and
    /// joined to it. What the tool took put back makes the part whole; and
    /// what is joined holds a whole tool more than what is cut, wherever the
    /// part's own corners are taken to stand.
    pub fn encloses(&self, step: &Step, [opened, cut, joined]: [f64; 3]) {
        let Part {
            what,
            volume,
            loose,
            ..
        } = self;
        let Step { takes, tool, .. } = step;
        let by = step.what;
        assert!(
            (cut - (volume - takes)).abs() <= *loose,
            "{what} cut by {by} encloses {cut} mm³, not {volume} less the {takes} the tool takes"
        );
        assert!(
            (cut + takes - opened).abs() <= *loose,
            "{what} encloses {opened} mm³, and {cut} cut by {by}, which takes {takes} out of it"
        );
        assert!(
            (joined - cut - tool.volume()).abs() <= WITHIN,
            "{what} encloses {joined} mm³ joined to {by} and {cut} cut by it, which are not one \
             tool of {} apart",
            tool.volume()
        );
    }

    /// The least and the most the part may enclose once `takes` is taken out of
    /// it away from its rounds.
    pub fn left_by(&self, takes: f64) -> [f64; 2] {
        let left = self.volume - takes;
        [left - self.loose, left + self.loose]
    }
}

/// The x each of the four boxes writes its corner at, and how far that is off
/// the two edges that run to it square to x.
const CORNERS: [(&str, f64); 4] = [
    ("40.", 0.0),
    ("40.00000003", 3e-8),
    ("40.00000006", 6e-8),
    ("40.0000001", 1e-7),
];

/// FreeCAD's block 40 by 30 by 20, bored through its height by a hole of
/// radius 6 about (20, 15), its corner at (40, 30, 20) written at each `x` of
/// [`CORNERS`] in turn: pulled out of the end face, 30 by 20, it raises on it
/// a pyramid as high as it is off.
fn boxes() -> impl Iterator<Item = (Part, f64)> {
    let file = include_str!("../fixtures/a_box_with_a_hole_exported_by_freecad.step");
    let corner = "#96 = CARTESIAN_POINT('',(40.,30.,20.));";
    assert!(
        file.contains(corner),
        "the box's corner #96 has moved in its file"
    );
    CORNERS.into_iter().map(move |(x, off)| {
        let pyramid = 30.0 * 20.0 * off / 3.0;
        let part = Part {
            what: format!("the box whose corner is written at x {x}"),
            text: file.replace(corner, &format!("#96 = CARTESIAN_POINT('',({x},30.,20.));")),
            volume: (40.0 * 30.0 - PI * 36.0) * 20.0 + pyramid,
            loose: WITHIN,
        };
        (part, pyramid)
    })
}

/// The four boxes, each with a post through it far from its corner.
pub fn boxes_bored() -> Vec<(Part, Vec<Step>)> {
    boxes()
        .map(|(part, _)| {
            let bore = Step {
                what: "a post of radius 3 through it",
                tool: Tool::Post {
                    at: [8.0, 8.0],
                    radius: 3.0,
                    low: -1.0,
                    high: 21.0,
                },
                takes: PI * 9.0 * 20.0,
            };
            (part, vec![bore])
        })
        .collect()
}

/// The four boxes, each with a block astride one of the three edges that end
/// at its corner: two the corner stands off, and the one along x it is pulled
/// out along.
pub fn boxes_notched_along_an_edge() -> Vec<(Part, Vec<Step>)> {
    let notch = |what, low, high| Step {
        what,
        tool: Tool::Block { low, high },
        takes: 3.0 * 10.0 * 3.0,
    };
    boxes()
        .map(|(part, _)| {
            let notches = vec![
                notch(
                    "a block astride its edge along y",
                    [37.0, 10.0, 17.0],
                    [43.0, 20.0, 23.0],
                ),
                notch(
                    "a block astride its upright edge",
                    [37.0, 27.0, 5.0],
                    [43.0, 33.0, 15.0],
                ),
                notch(
                    "a block astride its edge along x",
                    [10.0, 27.0, 17.0],
                    [20.0, 33.0, 23.0],
                ),
            ];
            (part, notches)
        })
        .collect()
}

/// The four boxes, each with a block over its corner, which takes the whole
/// pyramid with it.
pub fn boxes_with_the_corner_cut_off() -> Vec<(Part, Vec<Step>)> {
    boxes()
        .map(|(part, pyramid)| {
            let over = Step {
                what: "a block over its corner",
                tool: Tool::Block {
                    low: [36.0, 26.0, 16.0],
                    high: [44.0, 34.0, 24.0],
                },
                takes: 4.0 * 4.0 * 4.0 + pyramid,
            };
            (part, vec![over])
        })
        .collect()
}

/// The plate of [`plate_with_two_rounds`], its rounds about one centre, then
/// 4e-6 apart with the tip they share on the first, halfway and on the
/// second, each with how far that tip stands off the round further from it.
/// Taken as one round, about either centre, or as two, a plate gains or loses
/// the strip between them on the half of it the second bounds.
fn plates() -> impl Iterator<Item = (Part, f64)> {
    [(0.0, 0.0), (4e-6, 0.0), (4e-6, 0.5), (4e-6, 1.0)]
        .into_iter()
        .map(|(apart, share)| {
            let strip = apart * 10.0 * 10.0;
            let part = Part {
                what: format!(
                    "the plate whose rounds are centred {apart:e} apart, its tip {share} of the \
                     way between them,"
                ),
                text: plate_with_two_rounds(apart, share),
                volume: (30.0 * 20.0 + PI * 100.0 / 2.0) * 10.0,
                loose: strip + WITHIN,
            };
            (part, apart * share.max(1.0 - share))
        })
}

/// The four plates, each with a post through it far from its rounds.
pub fn plates_bored() -> Vec<(Part, Vec<Step>)> {
    plates()
        .map(|(part, _)| {
            let bore = Step {
                what: "a post of radius 3 through it",
                tool: Tool::Post {
                    at: [8.0, 8.0],
                    radius: 3.0,
                    low: -1.0,
                    high: 11.0,
                },
                takes: PI * 9.0 * 10.0,
            };
            (part, vec![bore])
        })
        .collect()
}

/// The four plates, each with a block astride the straight edge the second
/// round runs into, one over the corner where it does and one over the tip.
pub fn plates_cut_at_an_edge_and_at_a_corner() -> Vec<(Part, Vec<Step>)> {
    plates()
        .map(|(part, _)| {
            let steps = vec![
                Step {
                    what: "a block astride a straight edge",
                    tool: Tool::Block {
                        low: [12.0, 18.0, 8.0],
                        high: [18.0, 22.0, 12.0],
                    },
                    takes: 6.0 * 2.0 * 2.0,
                },
                Step {
                    what: "a block over the corner where a round begins",
                    tool: Tool::Block {
                        low: [28.0, 18.0, 8.0],
                        high: [32.0, 22.0, 12.0],
                    },
                    takes: (2.0 * 2.0 + under_a_round(10.0, 0.0, 2.0) - 2.0 * 8.0) * 2.0,
                },
                Step {
                    what: "a block over the tip its rounds share",
                    tool: Tool::Block {
                        low: [38.0, 8.0, 8.0],
                        high: [42.0, 12.0, 12.0],
                    },
                    takes: (under_a_round(10.0, -2.0, 2.0) - 4.0 * 8.0) * 2.0,
                },
            ];
            (part, steps)
        })
        .collect()
}

/// The radius of the bar's round, then the one a program that keeps its
/// numbers in single precision writes for it, 3.7e-8 more.
const BAR_ROUNDS: [f64; 2] = [2.5, 2.50000003725292];

/// The bar of [`bar_with_a_round`], its round of each of [`BAR_ROUNDS`], each
/// with how far its corners stand past its upright edges: 4.3e-4 for the
/// second, whose end, 5 by 10, may be taken at either.
fn bars() -> impl Iterator<Item = (Part, f64)> {
    BAR_ROUNDS.into_iter().map(|radius| {
        let past = past_the_flanks(radius);
        let part = Part {
            what: format!("the bar whose round is written {radius} in radius"),
            text: bar_with_a_round(radius),
            volume: (30.0 * 5.0 + PI * radius * radius / 2.0) * 10.0,
            loose: past * 5.0 * 10.0 + WITHIN,
        };
        (part, past)
    })
}

/// The two bars, each with a post through it, a block astride a flank's edge
/// and one over a corner the round begins at.
pub fn bars_cut() -> Vec<(Part, Vec<Step>)> {
    bars()
        .map(|(part, _)| {
            let steps = vec![
                Step {
                    what: "a post of radius 1 through it",
                    tool: Tool::Post {
                        at: [8.0, 2.5],
                        radius: 1.0,
                        low: -1.0,
                        high: 11.0,
                    },
                    takes: PI * 10.0,
                },
                Step {
                    what: "a block astride a straight edge",
                    tool: Tool::Block {
                        low: [12.0, 4.0, 8.0],
                        high: [18.0, 6.0, 12.0],
                    },
                    takes: 6.0 * 1.0 * 2.0,
                },
                Step {
                    what: "a block over a corner where the round begins",
                    tool: Tool::Block {
                        low: [28.0, 4.0, 8.0],
                        high: [32.0, 6.0, 12.0],
                    },
                    takes: (2.0 * 1.0 + under_a_round(2.5, 1.5, 2.5)) * 2.0,
                },
            ];
            (part, steps)
        })
        .collect()
}

/// A plate or a bar, and its square end, whose four edges run into none of its
/// rounds.
pub struct SquareEnd {
    pub part: Part,
    /// The number of the end's own face.
    pub face: u32,
    /// The two faces each edge of the end is between, and how long it is.
    pub edges: [([u32; 2], f64); 4],
    /// The two faces of the third edge at each corner of the end, the one that
    /// runs along a flank and tangent into a round: no chamfer nor fillet is
    /// asked of these, which the kernel declines on a part whose corners are
    /// right too.
    pub into_a_round: [[u32; 2]; 4],
    /// How close two places of the part are taken for one: a fifty-millionth
    /// of its reach, or a hundredth more than its corners stand off the edges
    /// that end there and than twice what they stand off the faces round them.
    pub hair: f64,
}

/// The four plates, whose end is 20 by 10, and the two bars, whose end is 5
/// by 10. The tip of a plate stands off one of its two rounds; the corners of a
/// bar stand off its upright edges.
pub fn square_ends() -> Vec<SquareEnd> {
    let plates = plates().map(|(part, off)| SquareEnd {
        part,
        face: 6,
        edges: [
            ([0, 6], 20.0),
            ([1, 6], 20.0),
            ([2, 6], 10.0),
            ([5, 6], 10.0),
        ],
        into_a_round: [[0, 2], [0, 5], [1, 2], [1, 5]],
        hair: (2e-8 * 40.0_f64).max(2.02 * off),
    });
    let bars = bars().map(|(part, off)| SquareEnd {
        part,
        face: 5,
        edges: [([0, 5], 5.0), ([1, 5], 5.0), ([2, 5], 10.0), ([4, 5], 10.0)],
        into_a_round: [[0, 2], [0, 4], [1, 2], [1, 4]],
        hair: (2e-8 * 32.5_f64).max(1.01 * off),
    });
    plates.chain(bars).collect()
}

/// The area between a circle of `radius` about the origin and the axis, from
/// `from` to `to` along it.
fn under_a_round(radius: f64, from: f64, to: f64) -> f64 {
    let up_to = |t: f64| {
        (t * (radius * radius - t * t).sqrt() + radius * radius * (t / radius).asin()) / 2.0
    };
    up_to(to) - up_to(from)
}
