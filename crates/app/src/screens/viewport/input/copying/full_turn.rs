use larissa_part::Variables;
use larissa_sketch::largest_count_around;

use crate::screens::sketch::LiveInput;

/// Brings a circular pattern's count down to what a full turn of its step
/// holds, the moment the two no longer agree, and answers that full turn for
/// as long as the count stands brought down to it. A panel reopened on a
/// pattern leaves its count alone until a field has been edited.
pub(crate) fn count_brought_down(live: &mut LiveInput, variables: &Variables) -> Option<usize> {
    if live.reopened {
        return None;
    }
    let largest = live.typed(1).and_then(largest_count_around);
    let count = live.typed(0).map(f64::round);
    let set_to = |live: &mut LiveInput, count: usize| {
        live.field(0).text = count.to_string();
        live.take(0, variables, None);
    };
    match (largest, count) {
        (Some(largest), Some(count)) if count > largest as f64 => {
            if live.brought_down != Some(count as usize) {
                live.asked_count = Some(count as usize);
            }
            set_to(live, largest);
            live.brought_down = Some(largest);
        }
        (Some(largest), Some(count)) if count == largest as f64 => {}
        (Some(largest), Some(count)) if live.brought_down == Some(count as usize) => {
            let asked = live.asked_count.unwrap_or(largest);
            set_to(live, asked.min(largest));
            live.brought_down = (asked > largest).then_some(largest);
        }
        _ => {
            live.brought_down = None;
            live.asked_count = None;
        }
    }
    live.brought_down
}
