use std::sync::Arc;

use egui::text::{LayoutJob, TextFormat};
use egui::{
    Align, Align2, Area, AreaState, Color32, Context, FontId, Frame, Galley, Id, Label, Layout,
    Margin, Order, Pos2, Rect, Response, RichText, Sense, Stroke, StrokeKind, TextStyle,
    TextWrapMode, Ui, WidgetText, pos2, vec2,
};

use crate::ui::over_the_view;
use crate::ui::theme::tokens::{
    ACCENT_AMBER, BACKGROUND_FLOATING, BACKGROUND_HOVER, BORDER_CONTROL, BORDER_GROUP,
    RADIUS_BUTTON, RADIUS_PILL, SPACING_L, SPACING_M, SPACING_S, SPACING_XXL, STATE_ERROR,
    STATE_ERROR_BACKGROUND, STATE_ERROR_TEXT, TEXT_BUTTON, TEXT_TITLE, TYPOGRAPHY_SIZES_BUTTON,
    TYPOGRAPHY_SIZES_DETAIL,
};

/// How tall a message stands, its dot how wide, and how far the dot stands
/// from the text, in points: `docs/redesign/source/part.html`, which the
/// tokens do not carry.
pub const MESSAGE_HEIGHT: f32 = 28.0;
const DOT: f32 = 7.0;
const DOT_GAP: f32 = 9.0;

/// How wide the border of a pill floating over a view is drawn.
const FLOATING_STROKE: f32 = 1.0;

/// How much wider than its row a pill floating over a view is: its margins and
/// its frame.
pub const FLOATING_SIDES: f32 = SPACING_XXL + SPACING_M + 2.0 * FLOATING_STROKE;

/// How far below a view's top edge the bottom of a pill floating over it
/// stands, its row `row_height` tall: its margin, its frame and its row. What
/// is set at the top of the view and clear of it stands below that.
pub const fn bottom_below_the_edge(row_height: f32) -> f32 {
    SPACING_XXL + 2.0 * (SPACING_S + FLOATING_STROKE) + row_height
}

/// A short run of text on a rounded patch of its own, set apart from what
/// stands beside it on a bar.
pub fn pill(ui: &mut Ui, text: &str) -> Response {
    patch(ui, |ui| note(ui, text, TEXT_BUTTON))
}

/// The same, no wider than `widest`: a text too long for it is cut short, the
/// whole of it on hover.
pub fn pill_within(ui: &mut Ui, text: &str, widest: f32) -> Response {
    let said = RichText::new(text)
        .color(TEXT_BUTTON)
        .size(TYPOGRAPHY_SIZES_DETAIL);
    patch(ui, |ui| cut_short(ui, said, widest - 2.0 * SPACING_L))
}

fn patch(ui: &mut Ui, contents: impl FnOnce(&mut Ui) -> Response) -> Response {
    Frame::new()
        .fill(BACKGROUND_HOVER)
        .corner_radius(RADIUS_BUTTON)
        .inner_margin(Margin::symmetric(SPACING_L as i8, SPACING_S as i8))
        .show(ui, contents)
        .inner
}

/// A name on a bar in the strongest ink, no wider than `widest`, cut short as
/// `pill_within` cuts its text.
pub fn name_within(ui: &mut Ui, name: &str, widest: f32) -> Response {
    let name = RichText::new(name).strong();
    ui.scope(|ui| cut_short(ui, name, widest)).inner
}

fn cut_short(ui: &mut Ui, text: RichText, widest: f32) -> Response {
    ui.set_max_width(widest.min(ui.available_width()).max(0.0));
    ui.add(Label::new(text).truncate())
}

/// A pill standing over a view, its middle on the view's and its top a little
/// below the view's, holding a row laid left to right. It sits on a layer of
/// its own, above the view: what lies under it is neither hovered nor clicked,
/// save by a drag already under way, which carries on over it.
///
/// The row is laid `row_height` tall from the start, the height of the
/// tallest thing it holds: a row that only grows once that thing is laid
/// leaves what came before it centred on the shorter band it was laid in.
pub fn floating_pill<R>(
    ctx: &Context,
    id: Id,
    view: Rect,
    row_height: f32,
    contents: impl FnOnce(&mut Ui) -> R,
) -> R {
    let top = pos2(view.center().x, view.top() + SPACING_XXL);
    let (at, inner) = pill_from(ctx, id, (top, view), row_height, contents);
    over_the_view::stands(ctx, at);
    inner
}

/// The same with the middle of its top at `top`, and where it stands: whoever
/// lays it there has seen to what else floats over the view.
pub fn pill_from<R>(
    ctx: &Context,
    id: Id,
    (top, view): (Pos2, Rect),
    row_height: f32,
    contents: impl FnOnce(&mut Ui) -> R,
) -> (Rect, R) {
    let size_before = AreaState::load(ctx, id).and_then(|state| state.size);
    let shown = Area::new(id)
        .order(Order::Middle)
        .interactable(ctx.dragged_id().is_none())
        .pivot(Align2::CENTER_TOP)
        .fixed_pos(top)
        .constrain_to(view)
        .show(ctx, |ui| {
            Frame::popup(ui.style())
                .stroke(Stroke::new(FLOATING_STROKE, BORDER_CONTROL))
                .corner_radius(RADIUS_PILL)
                .inner_margin(Margin {
                    left: SPACING_XXL as i8,
                    right: SPACING_M as i8,
                    top: SPACING_S as i8,
                    bottom: SPACING_S as i8,
                })
                .show(ui, |ui| {
                    ui.style_mut().wrap_mode = Some(TextWrapMode::Extend);
                    ui.spacing_mut().item_spacing.x = SPACING_XXL;
                    let row = vec2(ui.available_width(), row_height);
                    ui.allocate_ui_with_layout(row, Layout::left_to_right(Align::Center), contents)
                        .inner
                })
                .inner
        });
    // The pill is placed by the size it had the frame before: one that grew or
    // shrank stands off the middle until the next frame lays it again.
    if size_before != Some(shown.response.rect.size()) {
        ctx.request_repaint();
    }
    (shown.response.rect, shown.inner)
}

/// A name in the strongest ink, then what it stands on after a middle dot, as
/// a single text.
pub fn name_and_detail(ui: &mut Ui, name: &str, detail: &str) -> Response {
    let font = FontId::proportional(TYPOGRAPHY_SIZES_BUTTON);
    let mut job = LayoutJob::default();
    job.append(name, 0.0, TextFormat::simple(font.clone(), TEXT_TITLE));
    job.append(
        &format!(" · {detail}"),
        0.0,
        TextFormat::simple(font, TEXT_BUTTON),
    );
    ui.label(job)
}

/// A short note beside what a pill names, smaller, in the ink it is handed.
pub fn note(ui: &mut Ui, text: &str, ink: Color32) -> Response {
    ui.label(RichText::new(text).size(TYPOGRAPHY_SIZES_DETAIL).color(ink))
}

/// The same laid no wider than `widest`, on two lines when one is too short for it.
/// Past that it is cut short, the whole of it on hover and for whoever reads the
/// screen without seeing it.
pub fn note_within(ctx: &Context, text: &str, ink: Color32, widest: f32) -> Arc<Galley> {
    let font = FontId::proportional(TYPOGRAPHY_SIZES_DETAIL);
    let mut job = LayoutJob::simple(text.to_string(), font, ink, widest.max(0.0));
    job.wrap.max_rows = 2;
    ctx.fonts_mut(|fonts| fonts.layout_job(job))
}

/// What a message is said as, which colours its dot, its patch and its text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    /// What a gesture answers: a hint, a refusal, a confirmation.
    Said,
    /// What went wrong reaching the disk.
    Failed,
}

impl Tone {
    fn colours(self) -> (Color32, Color32, Color32, Color32) {
        match self {
            Self::Said => (ACCENT_AMBER, BACKGROUND_FLOATING, BORDER_GROUP, TEXT_BUTTON),
            Self::Failed => (
                STATE_ERROR,
                STATE_ERROR_BACKGROUND,
                STATE_ERROR,
                STATE_ERROR_TEXT,
            ),
        }
    }
}

/// A message on a patch with round ends, a dot before it, its middle at
/// `middle` on the row being laid — or pushed right of what the row already
/// holds, never over it, and cut short with the whole of it on hover when the
/// row has no room left for it. The text stays a label reading all of it, for
/// whoever reads the screen without seeing it.
pub fn message_pill(ui: &mut Ui, middle: f32, text: &str, tone: Tone) -> Response {
    let (dot, fill, border, ink) = tone.colours();
    let row = ui.max_rect();
    let from = ui.cursor().left();
    let around = SPACING_XXL + DOT + DOT_GAP + SPACING_XXL;
    let said = RichText::new(text).size(TYPOGRAPHY_SIZES_BUTTON).color(ink);
    let galley = WidgetText::from(said).into_galley(
        ui,
        Some(TextWrapMode::Truncate),
        (row.right() - from - around).max(0.0),
        TextStyle::Body,
    );
    let size = vec2(around + galley.size().x, MESSAGE_HEIGHT);
    let left = (middle - size.x / 2.0).min(row.right() - size.x).max(from);
    let patch = Rect::from_min_size(pos2(left, row.center().y - size.y / 2.0), size);

    let response = ui.allocate_rect(patch, Sense::hover());
    let painter = ui.painter();
    painter.rect(
        patch,
        RADIUS_PILL,
        fill,
        Stroke::new(1.0, border),
        StrokeKind::Inside,
    );
    let dot_at = pos2(patch.left() + SPACING_XXL + DOT / 2.0, patch.center().y);
    painter.circle_filled(dot_at, DOT / 2.0, dot);
    let text_at = Align2::LEFT_CENTER.align_size_within_rect(
        galley.size(),
        Rect::from_min_max(pos2(dot_at.x + DOT / 2.0 + DOT_GAP, patch.top()), patch.max),
    );
    ui.put(text_at, Label::new(galley));
    response
}
