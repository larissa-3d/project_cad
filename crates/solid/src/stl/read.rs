//! The two forms an STL file takes, each read in `f32` as it is written:
//! binary, an 80-byte header, the count of triangles and fifty bytes for
//! each; and clear text, one solid after another, each `solid` and a name on
//! a line, then facets, each a normal and an outer loop of three vertices,
//! up to `endsolid` and a name on a line — its keywords in any case, its
//! names in any encoding.

use std::iter::Peekable;

use glam::{DVec3, Vec3};

use super::Unread;

/// The file read as binary when its length is the one its count of triangles
/// makes, and as clear text otherwise when it begins with `solid`: a binary
/// header may begin with `solid` too, and the length is what tells the two
/// apart. Text that does not read and holds a NUL, as no text does and
/// nearly every binary file does, is a binary file refused by its count.
pub(super) fn triangles(bytes: &[u8]) -> Result<Vec<[DVec3; 3]>, Unread> {
    let length = bytes.len();
    let count = bytes
        .get(80..84)
        .and_then(|four| four.try_into().ok())
        .map(u32::from_le_bytes);
    if let Some(count) = count
        && usize::try_from(count)
            .ok()
            .and_then(|count| count.checked_mul(50)?.checked_add(84))
            == Some(length)
    {
        return binary(&bytes[84..]);
    }
    let opens_a_solid = bytes
        .trim_ascii_start()
        .get(..5)
        .is_some_and(|word| word.eq_ignore_ascii_case(b"solid"));
    if opens_a_solid {
        match clear_text(&String::from_utf8_lossy(bytes)) {
            Err(_) if bytes.contains(&0) => {}
            read => return read,
        }
    }
    Err(count.map_or(Unread::TooShort { length }, |count| {
        Unread::CountOffItsLength { count, length }
    }))
}

/// Each facet its normal, which is not read, its three corners and two bytes
/// of nothing.
fn binary(facets: &[u8]) -> Result<Vec<[DVec3; 3]>, Unread> {
    facets
        .as_chunks::<50>()
        .0
        .iter()
        .zip(1..)
        .map(|(facet, number)| {
            let read = |at: usize| {
                f32::from_le_bytes([facet[at], facet[at + 1], facet[at + 2], facet[at + 3]])
            };
            let corner = |at: usize| Vec3::new(read(at), read(at + 4), read(at + 8));
            finite([corner(12), corner(24), corner(36)], number)
        })
        .collect()
}

fn clear_text(text: &str) -> Result<Vec<[DVec3; 3]>, Unread> {
    let mut words = text
        .lines()
        .zip(1..)
        .flat_map(|(line, number)| {
            line.split_ascii_whitespace()
                .map(move |word| (number, word))
        })
        .peekable();
    let mut triangles = Vec::new();
    while words.peek().is_some() {
        let named = past(&mut words, "solid")?;
        past_the_name(&mut words, named);
        loop {
            let (line, word) = next(&mut words)?;
            if word.eq_ignore_ascii_case("endsolid") {
                past_the_name(&mut words, line);
                break;
            }
            if !word.eq_ignore_ascii_case("facet") {
                return Err(Unread::UnreadLine { line });
            }
            triangles.push(facet(&mut words, triangles.len() + 1)?);
        }
    }
    Ok(triangles)
}

/// Past the words left on `line`: the name a `solid` or an `endsolid` is
/// given, in whatever encoding it was written.
fn past_the_name<'a>(words: &mut Peekable<impl Iterator<Item = (usize, &'a str)>>, line: usize) {
    while words.next_if(|&(at, _)| at == line).is_some() {}
}

/// A facet past its `facet`: a normal, which is skipped, then a loop of
/// three vertices.
fn facet<'a>(
    words: &mut impl Iterator<Item = (usize, &'a str)>,
    number: usize,
) -> Result<[DVec3; 3], Unread> {
    past(words, "normal")?;
    for _ in 0..3 {
        next(words)?;
    }
    past(words, "outer")?;
    past(words, "loop")?;
    let corners = [vertex(words)?, vertex(words)?, vertex(words)?];
    past(words, "endloop")?;
    past(words, "endfacet")?;
    finite(corners, number)
}

fn vertex<'a>(words: &mut impl Iterator<Item = (usize, &'a str)>) -> Result<Vec3, Unread> {
    past(words, "vertex")?;
    let mut read = || {
        let (line, word) = next(words)?;
        word.parse::<f32>().map_err(|_| Unread::UnreadLine { line })
    };
    Ok(Vec3::new(read()?, read()?, read()?))
}

/// The line of the next word, which has to be `keyword` in any case.
fn past<'a>(
    words: &mut impl Iterator<Item = (usize, &'a str)>,
    keyword: &str,
) -> Result<usize, Unread> {
    match next(words)? {
        (line, word) if word.eq_ignore_ascii_case(keyword) => Ok(line),
        (line, _) => Err(Unread::UnreadLine { line }),
    }
}

fn next<'a>(
    words: &mut impl Iterator<Item = (usize, &'a str)>,
) -> Result<(usize, &'a str), Unread> {
    words.next().ok_or(Unread::Unfinished)
}

fn finite(corners: [Vec3; 3], facet: usize) -> Result<[DVec3; 3], Unread> {
    if corners.iter().all(|corner| corner.is_finite()) {
        Ok(corners.map(|corner| corner.as_dvec3()))
    } else {
        Err(Unread::NotFinite { facet })
    }
}
