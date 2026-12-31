//! The small search box: a field alone, and below it what was found. It finds the same as Start does.
use crate::search::{grouped, Group};
use crate::state::*;
use crate::ui::*;
use smooth_core::i18n::tr;
use smooth_core::{rect, Rect};

const W: f32 = 640.0;
const FIELD: f32 = 60.0;
const PAD: f32 = 10.0;
const ROW: f32 = 46.0;
const HEADING: f32 = 28.0;
/// Results in all, if the screen is high enough.
const MOST: usize = 9;
/// One of the buttons in the row that is chosen.
const BUTTON: f32 = 32.0;

type Found = Vec<(Option<Group>, Vec<usize>)>;

/// How far down the screen it begins. A bar at the top stays free.
fn top(st: &State, ctx: Ctx) -> f32 {
    (ctx.h * 0.2).max(crate::layout::strip(st) + 12.0).round()
}
fn height(all: &Found) -> f32 {
    if all.is_empty() {
        return FIELD;
    }
    FIELD + 2.0 * PAD + all.iter().map(|(g, v)| if g.is_some() { HEADING } else { 0.0 } + v.len() as f32 * ROW).sum::<f32>()
}
/// As many results as there is room for below the field, so that it never has to move.
fn found(st: &State, ctx: Ctx) -> Found {
    if st.draft(Field::Search).trim().is_empty() {
        return vec![];
    }
    let room = ctx.h - top(st, ctx) - crate::layout::strip(st) - 12.0;
    (2..=MOST).rev().map(|n| grouped(&st.results, n)).find(|all| height(all) <= room).unwrap_or_else(|| grouped(&st.results, 1))
}
/// The places of the results in the list, from top to bottom.
pub fn order(st: &State, ctx: Ctx) -> Vec<usize> {
    found(st, ctx).into_iter().flat_map(|g| g.1).collect()
}

pub fn size(st: &State, ctx: Ctx) -> (f32, f32) {
    (W.min(ctx.w - 24.0), height(&found(st, ctx)))
}
pub fn place(st: &State, ctx: Ctx) -> Rect {
    let (w, h) = size(st, ctx);
    rect(((ctx.w - w) / 2.0).round(), top(st, ctx), w, h)
}

pub fn draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area();
    let field = a.cut_top(FIELD);
    let hint = tr("Search apps, files and the web");
    let s = ui.spot(field, hint, FIELD / 2.0, Act::Field(Field::Search));
    (s.role, s.glow) = (Role::Field, None);
    let mut text = field.inset(20.0, 0.0);
    ui.p.icon(g::SEARCH, text.cut_left(22.0), 18.0, c.dim);
    text.cut_left(12.0);
    ui.edit(text, Field::Search, hint, 19.0);

    let all = found(st, ui.ctx);
    if all.is_empty() {
        return;
    }
    ui.p.fill(rect(field.x + 20.0, field.bottom() - 1.0, field.w - 40.0, 1.0), 0.5, c.track);
    let mut a = a.inset(PAD, PAD);
    for (group, places) in all {
        if let Some(g) = group {
            ui.text(g.name(), a.cut_top(HEADING).inset(12.0, 0.0), 12.0, 600, c.faint);
        }
        for i in places {
            row(ui, a.cut_top(ROW), i);
        }
    }
}

fn row(ui: &mut Ui, r: Rect, i: usize) {
    let (st, c) = (ui.st, ui.c);
    let h = &st.results[i];
    let q = r.inset(0.0, 1.5);
    let chosen = i == st.selected;
    let s = ui.spot(q, &format!("{}. {}", h.title, h.kind), 13.0, Act::Result(i));
    s.role = Role::Radio(chosen);
    s.alt = crate::search::menu(h);
    let mut r = q.inset(10.0, 0.0);
    ui.picture(&h.icon, r.cut_left(28.0).center(26.0, 26.0));
    r.cut_left(12.0);
    if chosen {
        ui.out.ring = Some((q, 13.0));
        // Enter opens it, and the arrow goes on to these.
        let mut side = r.cut_right(BUTTON * (h.more.len() + 1) as f32);
        let open = side.cut_left(BUTTON).center(28.0, 28.0);
        ui.plate(open, 9.0, c.track);
        ui.p.icon(g::ENTER, open, 13.0, c.dim);
        ui.spot(open, tr("Open"), 9.0, Act::Result(i)).tip = Some(tr("Open").into());
        for (glyph, name, act) in &h.more {
            let b = side.cut_left(BUTTON).center(28.0, 28.0);
            ui.p.icon(*glyph, b, 15.0, if *glyph == g::DELETE { c.bad } else { c.dim });
            ui.spot(b, name, 9.0, act.clone()).tip = Some((*name).into());
        }
    } else {
        let w = ui.p.measure(h.kind, 11.5, 400) + 4.0;
        ui.right(h.kind, r.cut_right(w), 11.5, 400, c.faint);
    }
    r.cut_right(8.0);
    if h.sub.is_empty() {
        ui.text(&h.title, r, 13.5, 600, c.text);
    } else {
        ui.text(&h.title, rect(r.x, r.y + 3.0, r.w, 20.0), 13.5, 600, c.text);
        ui.text(&h.sub, rect(r.x, r.y + 22.0, r.w, 17.0), 11.5, 400, c.dim);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::tests::{screen, state, Easel};
    use smooth_core::edit::TextBox;

    fn typed(q: &str) -> State {
        let mut st = state();
        st.apps = ["Notepad", "Notion", "Notes", "Steam"].iter().map(|n| smooth_platform::apps::App { id: n.to_lowercase(), name: n.to_string(), ..Default::default() }).collect();
        st.drafts.insert(Field::Search, TextBox::new(q));
        st.results = crate::search::results(&st, q);
        st.results.extend((0..6).map(|i| crate::search::file_hit(&smooth_platform::files::Hit { name: format!("not {i}.txt"), path: format!(r"C:\Texts\not {i}.txt"), folder: false })));
        crate::search::sort(&mut st.results);
        st
    }
    #[test]
    fn the_field_stays_where_it_is_and_the_results_fit() {
        for h in [480.0, 720.0, 1080.0, 1440.0] {
            let ctx = screen(h);
            let (alone, with) = (place(&typed(""), ctx), place(&typed("not"), ctx));
            assert_eq!(((alone.x, alone.y, alone.w), alone.h), ((with.x, with.y, with.w), FIELD), "{h}");
            assert!(with.h > alone.h && with.bottom() <= h - 12.0, "{h}: {with:?}");
        }
        assert!(order(&typed("not"), screen(480.0)).len() < order(&typed("not"), screen(1080.0)).len());
        assert_eq!(order(&typed(""), screen(1080.0)), [0; 0]);
    }
    #[test]
    fn every_result_can_be_clicked_and_only_the_chosen_one_has_buttons() {
        let (easel, ctx) = (Easel::new(), screen(1080.0));
        let mut st = typed("not");
        let order = order(&st, ctx);
        assert_eq!(order[0], 0, "the best one is chosen from the start");
        for chosen in &order {
            st.selected = *chosen;
            let out = easel.draw(&st, ctx, size(&st, ctx), draw);
            let of = |role: fn(Role) -> bool| out.spots.iter().filter(|s| role(s.role)).filter_map(|s| if let Act::Result(i) = s.act { Some(i) } else { None }).collect::<Vec<_>>();
            assert_eq!(of(|r| matches!(r, Role::Radio(_))), order);
            assert_eq!(of(|r| r == Role::Button), [*chosen]);
            let buttons = out.spots.iter().filter(|s| s.role == Role::Button).count();
            assert_eq!(buttons, 1 + st.results[*chosen].more.len());
            assert!(out.ring.is_some());
        }
    }
}
