//! A line cast at a body without a free form meets it as it did before there
//! was one, to the bit: planes and upright walls, whose crossings take sums,
//! products and square roots alone, which every machine rounds alike.
//!
//! Closes #1432 — what it must not break only; its criteria are answered in
//! `free_form.rs` beside this file and in `brep/tessellation/tests/free_form.rs`.
//! - No body without a free form takes other steps when a line is cast at it,
//!   not by a bit — `lines_cross_a_body_without_a_free_form_at_the_same_bits`

use glam::DVec3;

use super::{EPS, block, standing};

#[test]
fn lines_cross_a_body_without_a_free_form_at_the_same_bits() {
    let body = block([-20.0, -20.0, 0.0], [20.0, 20.0, 10.0])
        .cut_by(&standing([3.0, 1.0], 7.0, -1.0, 11.0))
        .expect("the block is bored through");
    let lines = [
        [[-31.0, 0.3, 1.1], [0.97, 0.11, 0.13]],
        [[-7.0, -29.0, 2.0], [0.31, 0.93, 0.05]],
        [[1.7, 26.0, 8.3], [-0.2, -1.4, -0.07]],
        [[17.0, 13.0, -6.0], [-0.3, -0.2, 0.9]],
    ];
    let found: Vec<Vec<(u64, i32)>> = lines
        .iter()
        .map(|line| {
            let [origin, direction] = line.map(DVec3::from);
            (body.crossings_along(origin, direction, EPS))
                .expect("a line clear of the edges")
                .into_iter()
                .map(|(at, step)| (at.to_bits(), step))
                .collect()
        })
        .collect();
    assert_eq!(
        found,
        [
            [
                (4_622_573_586_598_711_423, 1),
                (4_628_652_312_380_683_789, -1),
                (4_630_980_877_835_483_389, 1),
                (4_632_596_417_212_717_669, -1)
            ]
            .to_vec(),
            [
                (4_621_637_520_829_803_354, 1),
                (4_627_763_147_829_169_521, -1),
                (4_630_741_690_194_387_336, 1),
                (4_632_612_018_308_866_136, -1)
            ]
            .to_vec(),
            [
                (4_616_511_303_742_427_722, 1),
                (4_623_948_338_977_929_337, -1),
                (4_626_592_297_911_471_617, 1),
                (4_629_821_049_069_745_884, -1)
            ]
            .to_vec(),
            [
                (4_619_192_017_806_338_731, 1),
                (4_625_697_217_268_096_113, -1)
            ]
            .to_vec()
        ]
    );
}
