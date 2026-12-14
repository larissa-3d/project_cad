//! The two forms an STL file takes, each read in `f32` as it is written:
//! binary, an 80-byte header, the count of triangles and fifty bytes for
//! each; and clear text, `solid` and a name on the first line, then facets,
//! each a normal and an outer loop of three vertices, up to `endsolid`.

use glam::{DVec3, Vec3};

use super::Unread;

/// The file read as binary when its length is the one its count of triangles
/// makes, and as clear text otherwise when it is text beginning with
/// `solid`: a binary header may begin with `solid` too, and the length is
/// what tells the two apart.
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
    if let Ok(text) = std::str::from_utf8(bytes)
        && text.trim_start().starts_with("solid")
    {
        return clear_text(text);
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
    let mut words = text.lines().zip(1..).flat_map(|(line, number)| {
        line.split_ascii_whitespace()
            .map(move |word| (number, word))
    });
    let named = past(&mut words, "solid")?;
    let mut words = words.skip_while(|&(line, _)| line == named);
    let mut triangles = Vec::new();
    loop {
        match next(&mut words)? {
            (_, "endsolid") => return Ok(triangles),
            (_, "facet") => triangles.push(facet(&mut words, triangles.len() + 1)?),
            (line, _) => return Err(Unread::UnreadLine { line }),
        }
    }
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

/// The line of the next word, which has to be `keyword`.
fn past<'a>(
    words: &mut impl Iterator<Item = (usize, &'a str)>,
    keyword: &str,
) -> Result<usize, Unread> {
    match next(words)? {
        (line, word) if word == keyword => Ok(line),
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
