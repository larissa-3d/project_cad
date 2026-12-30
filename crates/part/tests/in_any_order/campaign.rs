//! Orders played one after the other, those that go wrong made small and printed.

use std::cell::Cell;
use std::ops::Range;
use std::sync::Once;

use super::{Asked, Replayable, Tally, order, smallest};

fn from_the_environment(name: &str) -> Option<u64> {
    std::env::var(name).ok()?.parse().ok()
}

pub fn asked_for() -> Range<u64> {
    let first = from_the_environment("CAO_FIRST_ORDER").unwrap_or(0);
    let count = from_the_environment("CAO_ORDERS").unwrap_or(2000);
    first..first + count
}

/// How many orders that fail are made small and printed.
const PRINTED: usize = 5;

thread_local! {
    static PLAYING: Cell<bool> = const { Cell::new(false) };
}

/// Keeps what panics as orders are played from being printed: it is told with
/// the order. The other tests run beside these, and say theirs.
fn in_silence<T>(work: impl FnOnce() -> T) -> T {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let told = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |panic| {
            if !PLAYING.get() {
                told(panic);
            }
        }));
    });
    PLAYING.set(true);
    let done = work();
    PLAYING.set(false);
    done
}

/// Plays each of the orders so, and tells those that go wrong.
pub fn keep_every_thing(
    orders: impl Iterator<Item = (u64, Vec<Asked>)>,
    plays: impl Fn(&[Asked]) -> Result<Tally, String> + Copy,
) -> Tally {
    let (mut tally, mut failing) = (Tally::default(), Vec::new());
    let told: Vec<String> = in_silence(|| {
        let mut told = Vec::new();
        for (seed, order) in orders {
            if let Ok(played) = plays(&order) {
                tally.add(played);
                continue;
            }
            failing.push(seed);
            if told.len() < PRINTED {
                let (order, wrong) = smallest(&order, plays);
                told.push(format!("seed {seed}, {wrong}\n{}\n", Replayable(&order)));
            }
        }
        told
    });
    println!("{tally:?}");
    assert!(
        failing.is_empty(),
        "{} orders go wrong: {failing:?}\n\n{}",
        failing.len(),
        told.join("\n"),
    );
    tally
}

pub fn drawn(seeds: Range<u64>) -> impl Iterator<Item = (u64, Vec<Asked>)> {
    seeds.map(|seed| (seed, order(seed)))
}
