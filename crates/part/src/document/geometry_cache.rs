//! The geometry of the whole part, written down beside the design that
//! produces it.
//!
//! The design stays the source of truth: this is only what replaying it came
//! to last time, kept so that opening a part shows it at once instead of
//! extruding and cutting everything again. A cache that is missing, damaged or
//! no longer answers to the design is dropped and the design replayed — it can
//! never be the reason a part refuses to open.
//!
//! Written when the part is put away, and not at the end of every gesture: a
//! part closed is a part nothing more is coming to, where a gesture is only
//! ever followed by another one.
//!
//! JSON rather than a binary format: what the cache saves is the rebuild, not
//! the reading. On a part of forty features the replay takes some seventy
//! milliseconds where reading its geometry back takes three, so a codec would
//! buy a couple of milliseconds and cost a dependency.

use std::io::{Read, Seek, Write};

use serde::{Deserialize, Serialize};

use crate::errors::PartFileError;
use crate::state::PartState;

/// At the root of the archive: the rebuilt geometry answers to the part as a
/// whole, and not to any one step of its design.
pub(super) const GEOMETRY_ENTRY: &str = "geometry.json";

/// Bumped when replaying the same design stops giving the same geometry — a
/// fix in the solver, in an extrusion, in a boolean. What was cached before
/// then holds the shape as it was computed, which is no longer the shape the
/// design describes. Also bumped when edges and vertices come to be named
/// another way, since a part opened on its cache trusts the names the cache
/// holds, and when the matter is written another way: 4
/// is the body that says which kernel computed it (#526). 5: a revolution of
/// straight runs is exact, and a declined step keeps its reason (#533). 6: a
/// revolution of a slanted run is exact (#536). 7: a plane meets a cylinder
/// or a cone at a slant along a conic (#552). 8: a plane a hair off square
/// to, or along, a wall's axis is laid exactly so, and a step built at a
/// lean the kernel reads unstably is noted (#552). 9: an ellipse raised is
/// exact, and the part stays exact after it (#571). 10: the solver stops at
/// a thousandth of a micron, and a replay lands the drawing there (#517).
/// 11: an area whose hole touches its outline is raised, pinched at the
/// touch, where the kernel declined it (#609). 12: an arc turned is a
/// sphere or a torus of the exact kernel, and the part stays exact after it
/// (#576). 13: a turn the exact kernel cannot make is a broken step, where
/// the flats made it and every step after it (#632). 14: a groove tangent to
/// its walls is laid about an axis leaning a hair, where the reading declined
/// it, and its end stays at the tangent (#633). 15: a fillet or a chamfer is
/// drawn from its sharp corner rather than laid as geometry, and a replay
/// draws it there (#617). 16: a coaxial surface a hair from touching a
/// sphere or a torus, or from a rim on it, is moved onto it, and a rim
/// another surface crosses along parts a ring (#626). 17: an arc of an
/// ellipse a hair from round is an arc of the circle of its mean, its
/// corners laid on it (#574). 18: an exact body carries the names of its
/// edges and its vertices, and the number each piece of a parted face
/// replaced (#582). 19: a piece of a parted face answers to a number of its
/// own, apart from the steps', so a later step's numbers stay put (#682). 20:
/// two cylinders or elliptic walls at a skew angle meet along their curve,
/// where the kernel declined them, and a pair a hair off square or parallel
/// is laid exactly so (#577). 21: a cone meets a cylinder, an elliptic wall
/// or another cone off its axis along the curve read along its rulings,
/// where the kernel declined it (#577). 22: a face of a wall wider than a
/// turn and a meet with two samples beside its end are cut into triangles,
/// where the step was declined as undrawn (#707). 23: a face along a meet
/// curve is boxed by the curve's true extremes, and a wall touching a shaft
/// exactly and a bore beside it only within the tolerance is cut where the
/// three meet, where the step was refused as unverified (#775, #776). 24: a
/// curve's centre laid on the curve, or a tangency with a trait running
/// through the centre, is refused where it was laid untrue or shrank the
/// curve to nothing (#1037, #1038). 25: a rule that would turn a shape
/// against a horizontal or vertical value it carries is refused, where it was
/// laid and the value driven to nothing (#1042). 26: two points a value holds
/// apart are not made one, where they were and the value measured nothing
/// (#1036). 27: a drag that would carry a shape whole, a fixed point it did not
/// grab among it, is refused, where the fixed point travelled with the hand
/// (#1041). 28: a fixed trait or curve stays when a rule laid against it can be
/// held by moving the free one, and a point put on a trait can bring its whole
/// shape (#1040). 29: « Colinéaire » between two sides an angle holds apart is
/// refused, where it was laid by shrinking them to nothing (#1044). 30: a rule
/// bringing a trait through a point a value holds off it is refused, where it
/// was laid and the value measured nothing (#1054). 31: half an ellipse whose
/// end is made one with its own centre goes, or the merge is refused while a
/// length on either axis holds it, where its axes were laid anew and an area
/// appeared (#1043).
/// 32: an angle whose side is shorter than the drawing's use precision keeps
/// what it owes and is no longer turned, and one on a side longer than that is
/// turned however small the drawing, where the line sat at a fixed millionth
/// (#1060).
/// 33: an arc of ellipse whose two ends are made one is refused while a length
/// on either axis holds it, where it went and took the value with it (#1063).
/// 34: a curve's centre slid along a trait to the curve's fixed end stops short
/// of shrinking the curve below a tenth of its size or turning it inside out,
/// where it shrank or flipped it (#1065).
/// 35: a face a chamfer or a fillet step parts in one cut and takes a piece of
/// whole in another keeps its number whichever edge is named first, where it
/// answered to a piece number in one order (#954).
/// 36: a tangency keeps the curve's radius whichever was clicked first,
/// moving the trait or the centre instead, where it shared the gap with the
/// radius when the trait came first (#1160).
/// 37: a point held on a circle, an arc or an ellipse and laid on its centre is
/// sent back to the curve, where its hold dropped out and the point stayed on
/// the centre (#1159, #1163).
/// 38: a tangency to an arc that both click orders refused is tried again with
/// the arc's size held, the arc coming to the trait whole, where it was
/// refused (#1167).
/// 39: a point held on an ellipse close to its centre is brought onto it in
/// steps of the drawing's size, where the ellipse was stretched (#1170).
/// 40: a « Coïncidence » that brings a curve whole lets the point it carries
/// settle onto both things it is held on, where it stayed where the curve
/// dropped it and the rule was refused or laid the wrong way round (#1076).
/// 41: a tangency to a circle a trait's end is held on brings the two together
/// at that end before it lands, where it was refused (#1179).
/// 42: a wall passing a hair through a curve is crossed twice rather than taken
/// to touch it, so a step refused or built crossed there is built (#853).
/// 43: a rim passing a hair beside an elliptic wall is crossed twice rather
/// than taken to touch it, so a step refused there is built (#871).
/// 44: a ring cut or joined by a coaxial body where its chart is cut is built,
/// where the step was refused (#705).
/// 45: two planes a hair off parallel cross along the line their corners stand
/// on, and curves meeting at a shallow angle are read where they run, so a step
/// refused there is built (#707).
/// 46: a body whose triangles are missing, or cross, at its first cut is cut
/// again finer, and one drawn crossed or not at all is drawn right (#786).
/// 47: such a body is first cut again without the rays a third wall carries
/// between two walls a hair off parallel, which draws whole a body with a cap
/// that no finer cut lays out (#866).
/// 48: such a body is then cut again with the samples two touching edges leave
/// about a tolerance apart made one place, which draws whole a wall no finer
/// cut lays out (#872).
/// 49: such a body is cut again last at a tenth of the tolerance, which draws
/// uncrossed two walls a hair apart that no nearer cut parts (#755).
/// 50: a step on two cylinders a hair off parallel, closer than a chord's sag,
/// is built where its drawing holds, where it was refused (#706).
/// 51: a step on an elliptic wall or a cone closer than a chord's sag to a wall
/// is built where its drawing holds, where it was refused (#720).
/// 52: the curve a cone meets a wall along is parted at every stretch of
/// rulings that miss the wall, however narrow, and read where the wall passes
/// through the cone's apex out of the part's box, so a step refused where the
/// wall passes a hair beside the apex, or through it that far off, is built
/// (#577).
/// 53: a step cutting a hole in the flank of a pointed cone, or joining a rod
/// through it, is built where its drawing holds, where it was refused (#711).
/// 54: two walls decided to touch at one point touch wherever they stand within
/// the tolerance, and a cone's curve is seen on a third wall a hair beside it,
/// so a step refused since 42 is built again (#1301).
/// 55: a circular pattern keeps what it laid, rank by rank, which a cache
/// written before does not know (#931).
/// 56: the chart of a torus whose tube reaches the axis is centred on its
/// crest, where it was centred on the arc turned: a face cached so would be
/// closed along the floor of a pole it does not reach (#1316).
/// 57: a ball cut or joined through its centre by a bore, a shaft or a round
/// whose rim runs by a pole of its chart is read about another axis, so a step
/// refused there is built (#1209).
/// 58: a STEP file whose trimmed circle has its middle on the axis it is turned
/// about, or whose cone rises by less than the file's uncertainty, is declined
/// where a rounding chose its side, so a part standing on one is read again
/// (#1210).
/// 59: a line meets a torus, a cone or a ball at every root however far from
/// the origin they stand, so a step refused there for a root lost is built
/// (#1328).
/// 60: a rim a bend shares with a straight pipe, a cone, a ball or a second bend
/// is drawn with the points of both, where it had the first bend's alone, so a
/// step refused there is built and the triangles along such a rim change
/// (#1311).
/// 61: a body whose folds that stay use up a count of triangles looked at, and
/// that no way of cutting it draws right, is declined, so a step drawn crossed,
/// often after minutes, is refused, and a few are drawn finer (#1335).
/// 62: a STEP file whose ball or ring has several faces, one of them turned
/// over, is declined where a few opened crossing themselves, so a part standing
/// on one is read again (#1346).
/// 63: a body far from the origin is drawn as finely as its size asks, so a
/// step there refused for a drawing that crossed is built (#1347).
/// 64: a hole or a post clear of the face of a round about its axis is no
/// longer declined, so a step refused in a rounded shaft's flat top is built
/// (#1402).
/// 65: an edge of a closed run of tangent edges, round a flat face and square to
/// its walls, is chamfered or rounded with the whole run, so a step refused
/// there is built (#1403).
/// 66: a run asked for its least round corner's radius or more is blended at that
/// radius, so a step refused there is built (#1417).
/// 67: a run asked for its walls' height or more is blended down to its flat
/// foot, so a step refused there is built (#1423).
/// 68: a key asked for half its width or more is blended at half its width, its
/// flat top gone, so a step refused there is built (#1431).
/// 69: a distance from a point to a trait is landed by carrying one of the two
/// square to the other, so a drawing replayed may stand elsewhere, and a value
/// refused there is taken (#1434).
/// 70: a lean the kernel reads as none is no longer noted unstable, so a step
/// saved with that alert is read again (#1422).
/// 71: a cone met metres from the origin, or a hair from its point, is measured
/// right, so a step refused there is built and a curve of it may be laid a
/// rounding away (#1419).
/// 72: a distance from a point to a trait changes fewer sizes nobody typed, so a
/// drawing replayed may stand elsewhere (#1439).
/// 74: a run of tangent edges whose two ends meet at a sharp corner is chamfered
/// or rounded whole, so a step refused there is built, and one that took an edge
/// of it alone goes round it (#1467).
///
/// Since #1196 a part may stand on a STEP file, so every change of the STEP
/// reader that alters what it gives for a file it already read bumps it too.
/// That replays the part and no more: its drawings and blends name the faces of
/// that body by number, which such a change has to keep.
const REBUILT_BY: u32 = 74;

#[derive(Serialize, Deserialize)]
struct Cached<S> {
    rebuilt_by: u32,
    /// A print of the design this geometry was rebuilt from.
    design: u64,
    state: S,
}

pub(super) fn write<W: Write + Seek>(
    archive: &mut zip::ZipWriter<W>,
    options: zip::write::SimpleFileOptions,
    state: &PartState,
    design: &[impl AsRef<[u8]>],
) -> Result<(), PartFileError> {
    archive.start_file(GEOMETRY_ENTRY, options)?;
    archive
        .write_all(&encoded(state, design)?)
        .map_err(zip::result::ZipError::from)?;
    Ok(())
}

/// The geometry as the archive carries it: the state itself, and what it was
/// rebuilt from.
pub(super) fn encoded(
    state: &PartState,
    design: &[impl AsRef<[u8]>],
) -> Result<Vec<u8>, PartFileError> {
    Ok(serde_json::to_vec(&Cached {
        rebuilt_by: REBUILT_BY,
        design: fingerprint(design),
        state,
    })?)
}

/// The geometry the archive carries, when it is still the geometry that design
/// rebuilds to.
pub(super) fn read<R: Read + Seek>(
    archive: &mut zip::ZipArchive<R>,
    design: &[impl AsRef<[u8]>],
) -> Option<PartState> {
    let mut entry = archive.by_name(GEOMETRY_ENTRY).ok()?;
    // Read whole rather than parsed as it inflates: serde_json asks an
    // unbuffered reader for one byte at a time, which costs more than the
    // replay this is here to save.
    let mut content = Vec::new();
    entry.read_to_end(&mut content).ok()?;
    let cached: Cached<PartState> = serde_json::from_slice(&content).ok()?;
    (cached.rebuilt_by == REBUILT_BY && cached.design == fingerprint(design)).then_some(PartState {
        broken_unread: true,
        ..cached.state
    })
}

/// Enough of the design to tell it apart from another one, in eight bytes.
///
/// Taken over every file the design is written as — the index, each step's
/// folder in the order the index names them, and last the STEP file the part
/// stands on when it stands on one — so that a design edited by any hand other
/// than a save, the only way the two can fall out of step since they are
/// written together, leaves its cache behind rather than showing a shape the
/// part no longer describes. A print over the index alone would miss every
/// stroke, which is where the drawing is.
fn fingerprint(design: &[impl AsRef<[u8]>]) -> u64 {
    design
        .iter()
        .flat_map(AsRef::as_ref)
        .fold(0xcbf2_9ce4_8422_2325, |print, byte| {
            (print ^ u64::from(*byte)).wrapping_mul(0x0000_0100_0000_01b3)
        })
}

#[cfg(test)]
mod tests;
