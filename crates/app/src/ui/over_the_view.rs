//! What floats over a view and says so, for what is laid after it to find room
//! beside it.

use egui::{Context, Id, Rect};

#[derive(Clone, Default)]
struct Floating {
    pass: u64,
    at: Vec<Rect>,
}

/// Something is drawn there in this pass.
pub fn stands(ctx: &Context, at: Rect) {
    let pass = ctx.cumulative_pass_nr();
    ctx.data_mut(|data| {
        let floating = data.get_temp_mut_or_default::<Floating>(Id::NULL);
        if floating.pass != pass {
            floating.at.clear();
        }
        floating.pass = pass;
        floating.at.push(at);
    });
}

/// Where everything drawn in this pass so far that said so stands.
pub fn all(ctx: &Context) -> Vec<Rect> {
    let pass = ctx.cumulative_pass_nr();
    let floating = ctx.data(|data| data.get_temp::<Floating>(Id::NULL));
    let floating = floating.filter(|floating| floating.pass == pass);
    floating.map_or_else(Vec::new, |floating| floating.at)
}
