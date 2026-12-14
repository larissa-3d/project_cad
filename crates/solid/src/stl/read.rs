//! The two forms an STL file takes, each read in `f32` as it is written:
//! binary, an 80-byte header, the count of triangles and fifty bytes for
//! each; and clear text, `solid` and a name on the first line, then facets,
//! each a normal and an outer loop of three vertices, up to `endsolid`.

use glam::{DVec3, Vec3};

/// The triangles of a binary file, when its length is the one its count of
/// triangles makes: a header may begin with `solid` as clear text does, and
/// the length is what tells the two apart.
pub(super) fn binary(bytes: &[u8]) -> Option<Vec<[DVec3; 3]>> {
    let count = u32::from_le_bytes(bytes.get(80..84)?.try_into().ok()?);
    let length = usize::try_from(count)
        .ok()?
        .checked_mul(50)?
        .checked_add(84)?;
    if length != bytes.len() {
        return None;
    }
    let triangles = bytes[84..].as_chunks::<50>().0.iter().map(|facet| {
        let number = |at: usize| {
            f32::from_le_bytes([facet[at], facet[at + 1], facet[at + 2], facet[at + 3]])
        };
        let corner = |at: usize| Vec3::new(number(at), number(at + 4), number(at + 8)).as_dvec3();
        [corner(12), corner(24), corner(36)]
    });
    Some(triangles.collect())
}

pub(super) fn clear_text(bytes: &[u8]) -> Option<Vec<[DVec3; 3]>> {
    let text = std::str::from_utf8(bytes).ok()?;
    let (first, rest) = text.trim_start().split_once('\n')?;
    if first.split_ascii_whitespace().next()? != "solid" {
        return None;
    }
    let mut words = rest.split_ascii_whitespace();
    let mut triangles = Vec::new();
    loop {
        match words.next()? {
            "endsolid" => return Some(triangles),
            "facet" => triangles.push(facet(&mut words)?),
            _ => return None,
        }
    }
}

/// A facet past its `facet`: a normal, which is skipped, then a loop of
/// three vertices.
fn facet<'a>(words: &mut impl Iterator<Item = &'a str>) -> Option<[DVec3; 3]> {
    past(words, &["normal"])?;
    words.nth(2)?;
    past(words, &["outer", "loop"])?;
    let corners = [vertex(words)?, vertex(words)?, vertex(words)?];
    past(words, &["endloop", "endfacet"])?;
    Some(corners)
}

fn vertex<'a>(words: &mut impl Iterator<Item = &'a str>) -> Option<DVec3> {
    past(words, &["vertex"])?;
    let mut number = || words.next()?.parse::<f32>().ok();
    Some(Vec3::new(number()?, number()?, number()?).as_dvec3())
}

/// Whether the next words are `keywords`, in order.
fn past<'a>(words: &mut impl Iterator<Item = &'a str>, keywords: &[&str]) -> Option<()> {
    keywords
        .iter()
        .all(|keyword| words.next() == Some(*keyword))
        .then_some(())
}
