//! An STL file no exporter meant to write — cut short, its count of
//! triangles off its length, a line that is not what an STL holds, a corner
//! that is not a number — refused by a case that names what is wrong: never
//! read as triangles, and never a panic.
//!
//! Closes #1186 — the whole transcription is in
//! `crates/solid/tests/a_part_read_from_stl.rs`; this is the third
//! criterion's bullet, the kernel's half of it. The message the user reads
//! is `larissa_app`'s. Facets and lines are numbered from 1, the way a person
//! counts them.
//! - A file with a corrupt header is refused with a named error — a file
//!   shorter than a binary header, empty or not, is refused as too short, by
//!   its length — `a_file_shorter_than_a_binary_header_is_refused_as_too_short`;
//!   a binary file cut short is refused by the count its header declares and
//!   the length it has, whether its header begins with `solid` or not —
//!   `a_binary_file_cut_short_is_refused_by_its_count_whatever_its_header_begins_with`;
//!   so is one holding bytes past its count —
//!   `a_binary_file_holding_bytes_past_its_count_is_refused_by_its_count`;
//!   and so is a file that is neither binary nor clear text, read as the
//!   binary it is not —
//!   `a_file_neither_binary_nor_clear_text_is_refused_by_its_count`; a clear
//!   text ending before its `endsolid` is refused as unfinished —
//!   `a_clear_text_cut_before_its_endsolid_is_refused_as_unfinished`; a line
//!   of it that is not what an STL holds is refused by its number —
//!   `a_clear_text_line_that_is_not_what_an_stl_holds_is_refused_by_its_number`;
//!   a corner that is not a finite number is refused by its facet, in binary
//!   and in clear text —
//!   `a_corner_that_is_not_a_finite_number_is_refused_by_its_facet`; while a
//!   normal that is not a number, which some exporters write for a facet of
//!   no area and which is never read, refuses nothing —
//!   `a_normal_that_is_not_a_number_refuses_nothing`

use glam::Vec3;
use larissa_solid::stl::{self, Unread};

/// A tetrahedron with its right angle at (-7.25, 2.5, 0.75) and its legs 10,
/// 20 and 30 long along the axes, its faces turned outwards.
const TETRAHEDRON: [[[f32; 3]; 3]; 4] = [
    [[-7.25, 2.5, 0.75], [-7.25, 22.5, 0.75], [2.75, 2.5, 0.75]],
    [[-7.25, 2.5, 0.75], [2.75, 2.5, 0.75], [-7.25, 2.5, 30.75]],
    [[-7.25, 2.5, 0.75], [-7.25, 2.5, 30.75], [-7.25, 22.5, 0.75]],
    [[2.75, 2.5, 0.75], [-7.25, 22.5, 0.75], [-7.25, 2.5, 30.75]],
];

/// The tetrahedron's facets as a binary STL writes them: each normal, then
/// its three corners.
fn tetrahedron_facets() -> [[[f32; 3]; 4]; 4] {
    TETRAHEDRON.map(|corners| {
        let [a, b, c] = corners.map(Vec3::from_array);
        let normal = (b - a).cross(c - a).normalize();
        [normal.to_array(), corners[0], corners[1], corners[2]]
    })
}

/// A binary STL: `header` padded to 80 bytes, the count of `facets`, then
/// each facet's twelve numbers and two bytes of nothing.
fn binary(header: &[u8], facets: &[[[f32; 3]; 4]]) -> Vec<u8> {
    let mut bytes = header.to_vec();
    bytes.resize(80, 0);
    bytes.extend_from_slice(&(facets.len() as u32).to_le_bytes());
    for facet in facets {
        for number in facet.as_flattened() {
            bytes.extend_from_slice(&number.to_le_bytes());
        }
        bytes.extend_from_slice(&[0, 0]);
    }
    bytes
}

/// The tetrahedron as a clear text STL: `solid` on line 1, seven lines for
/// each facet from line 2, and `endsolid` on line 30.
const TETRAHEDRON_IN_CLEAR_TEXT: &str = "\
solid tetrahedron
  facet normal 0.000000e+00 0.000000e+00 -1.000000e+00
    outer loop
      vertex -7.250000e+00 2.500000e+00 7.500000e-01
      vertex -7.250000e+00 2.250000e+01 7.500000e-01
      vertex 2.750000e+00 2.500000e+00 7.500000e-01
    endloop
  endfacet
  facet normal 0.000000e+00 -1.000000e+00 0.000000e+00
    outer loop
      vertex -7.250000e+00 2.500000e+00 7.500000e-01
      vertex 2.750000e+00 2.500000e+00 7.500000e-01
      vertex -7.250000e+00 2.500000e+00 3.075000e+01
    endloop
  endfacet
  facet normal -1.000000e+00 0.000000e+00 0.000000e+00
    outer loop
      vertex -7.250000e+00 2.500000e+00 7.500000e-01
      vertex -7.250000e+00 2.500000e+00 3.075000e+01
      vertex -7.250000e+00 2.250000e+01 7.500000e-01
    endloop
  endfacet
  facet normal 8.571429e-01 4.285714e-01 2.857143e-01
    outer loop
      vertex 2.750000e+00 2.500000e+00 7.500000e-01
      vertex -7.250000e+00 2.250000e+01 7.500000e-01
      vertex -7.250000e+00 2.500000e+00 3.075000e+01
    endloop
  endfacet
endsolid tetrahedron
";

/// The clear text with each line numbered in `replaced` written instead as
/// what stands beside its number.
fn clear_text_with(replaced: &[(usize, &str)]) -> String {
    TETRAHEDRON_IN_CLEAR_TEXT
        .lines()
        .enumerate()
        .map(|(index, line)| {
            replaced
                .iter()
                .find(|(number, _)| *number == index + 1)
                .map_or(line, |(_, instead)| instead)
        })
        .map(|line| format!("{line}\n"))
        .collect()
}

/// How many triangles the file reads as, or the case it is refused by.
fn read(bytes: &[u8]) -> Result<usize, Unread> {
    stl::read(bytes, 1.0).map(|body| body.triangles().len())
}

#[test]
fn a_file_shorter_than_a_binary_header_is_refused_as_too_short() {
    let header_cut = &binary(b"a tetrahedron written by hand", &tetrahedron_facets())[..60];

    assert_eq!(read(&[]), Err(Unread::TooShort { length: 0 }));
    assert_eq!(read(header_cut), Err(Unread::TooShort { length: 60 }));
}

#[test]
fn a_binary_file_cut_short_is_refused_by_its_count_whatever_its_header_begins_with() {
    for header in [&b""[..], &b"solid tetrahedron, binary all the same"[..]] {
        let whole = binary(header, &tetrahedron_facets());
        let cut = &whole[..whole.len() - 20];

        assert_eq!(
            read(cut),
            Err(Unread::CountOffItsLength {
                count: 4,
                length: 84 + 4 * 50 - 20,
            }),
            "a file of four facets cut 20 bytes short, its header {:?}",
            String::from_utf8_lossy(header),
        );
    }
}

#[test]
fn a_binary_file_holding_bytes_past_its_count_is_refused_by_its_count() {
    let mut bytes = binary(b"", &tetrahedron_facets());
    bytes[80..84].copy_from_slice(&3u32.to_le_bytes());

    assert_eq!(
        read(&bytes),
        Err(Unread::CountOffItsLength {
            count: 3,
            length: 84 + 4 * 50,
        }),
    );
}

#[test]
fn a_file_neither_binary_nor_clear_text_is_refused_by_its_count() {
    let wavefront = b"\
# the tetrahedron, as a Wavefront OBJ rather than an STL
v -7.25 2.5 0.75
v 2.75 2.5 0.75
v -7.25 22.5 0.75
v -7.25 2.5 30.75
f 1 3 2
f 1 2 4
f 1 4 3
f 2 3 4
";
    let declared = u32::from_le_bytes(wavefront[80..84].try_into().unwrap());

    assert_eq!(
        read(wavefront),
        Err(Unread::CountOffItsLength {
            count: declared,
            length: wavefront.len(),
        }),
    );
}

#[test]
fn a_clear_text_cut_before_its_endsolid_is_refused_as_unfinished() {
    let two_facets: String = TETRAHEDRON_IN_CLEAR_TEXT
        .lines()
        .take(15)
        .map(|line| format!("{line}\n"))
        .collect();

    assert_eq!(read(two_facets.as_bytes()), Err(Unread::Unfinished));
}

#[test]
fn a_clear_text_line_that_is_not_what_an_stl_holds_is_refused_by_its_number() {
    let with_commas =
        clear_text_with(&[(5, "      vertex -7,250000e+00 2,250000e+01 7,500000e-01")]);

    assert_eq!(
        read(with_commas.as_bytes()),
        Err(Unread::UnreadLine { line: 5 }),
        "a vertex written with decimal commas, as an exporter under a French \
         locale writes it, on line 5",
    );
}

#[test]
fn a_corner_that_is_not_a_finite_number_is_refused_by_its_facet() {
    let mut facets = tetrahedron_facets();
    facets[1][1][0] = f32::NAN;
    let in_binary = binary(b"", &facets);
    let in_clear_text = clear_text_with(&[(19, "      vertex -7.250000e+00 inf 3.075000e+01")]);

    assert_eq!(
        read(&in_binary),
        Err(Unread::NotFinite { facet: 2 }),
        "the first corner of the second facet is not a number",
    );
    assert_eq!(
        read(in_clear_text.as_bytes()),
        Err(Unread::NotFinite { facet: 3 }),
        "the second corner of the third facet is infinite",
    );
}

#[test]
fn a_normal_that_is_not_a_number_refuses_nothing() {
    let facets = tetrahedron_facets().map(|[_, a, b, c]| [[f32::NAN; 3], a, b, c]);
    let no_normal = "  facet normal nan nan nan";
    let in_clear_text = clear_text_with(&[
        (2, no_normal),
        (9, no_normal),
        (16, no_normal),
        (23, no_normal),
    ]);

    assert_eq!(read(&binary(b"", &facets)), Ok(4));
    assert_eq!(read(in_clear_text.as_bytes()), Ok(4));
}
