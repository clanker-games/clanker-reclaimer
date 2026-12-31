//! The menu Esc opens (the engine's A201), as the owner picked it on
//! 2026-12-31: the sub's own console. The rows are its switches, the sea is
//! seen through its porthole, and the dials under it are the dive's.

use engine::prelude::*;

use crate::colors::*;
use crate::{World, view};

/// The porthole, and the radius of its glass.
pub const PORTHOLE: Vec2 = Vec2 { x: 76.0, y: 72.0 };
pub const GLASS: f32 = 43.0;
/// The porthole's rings, each from its radius in to the next one's.
const RINGS: [(f32, Color); 5] = [
    (54.0, INK),
    (52.0, HULL_LIGHT),
    (50.0, HULL_DARK),
    (46.0, INK),
    (GLASS, INK),
];
/// Its bolts: how far out they are, and how far along each axis at an eighth
/// of a turn past it.
const BOLTS: [(f32, f32); 8] = [
    (45.0, 19.0),
    (19.0, 45.0),
    (-19.0, 45.0),
    (-45.0, 19.0),
    (-45.0, -19.0),
    (-19.0, -45.0),
    (19.0, -45.0),
    (45.0, -19.0),
];

/// The dials: the middle of each one's foot, and its radius.
const DIALS: [Vec2; 2] = [Vec2 { x: 46.0, y: 148.0 }, Vec2 { x: 108.0, y: 148.0 }];
const DIAL: f32 = 22.0;
/// How far over the foot, in radians, a needle rests at empty and at full.
const REST: f32 = 0.3;

/// The screen over the rows, and the strip under them.
pub const SCREEN: Rect = Rect::new(142.0, 14.0, 168.0, 24.0);
pub const STRIP: Rect = Rect::new(142.0, 149.0, 168.0, 13.0);
/// The height of a row that has room for its whole switch.
const TALL: f32 = 26.0;

/// The console's colors, for the title screen and the controls, and where the
/// switches are.
pub const LOOK: MenuLook = MenuLook {
    font: MenuFont::Pixel,
    back: 0x14204a,
    row: 0x3a3d5c,
    chosen: 0xa8472b,
    edge: 0xe58b2a,
    ink: 0xeef6f2,
    dim: 0x8fd3bd,
    warn: 0xffd35c,
    rows: Some(MenuRows { at: (142.0, 43.0), wide: 168.0, pitch: 34.0, gap: 3.0, foot: 148.0 }),
};

/// What a dial says and the share it is at, from 0 to 1.
pub fn dials(world: &World) -> [(&'static str, f32); 2] {
    let now = world.readout();
    match (now.diver_air, now.diver_health) {
        (Some(air), Some(health)) => [("AIR", air), ("DIVER", health)],
        _ => [("AIR", now.air), ("HULL", now.hull)],
    }
}

/// The dive this is, and the bank those before it filled.
pub fn tally(world: &World) -> (String, String) {
    let under_way = u32::from(world.payoff.is_none());
    (format!("DIVE {}", world.career.dives + under_way), format!("BANK ${}", world.career.bank))
}

fn span(d: &mut DrawList, left: f32, right: f32, y: f32, color: Color) {
    if right > left {
        d.rect(Rect::new(left, y, right - left, 1.0), color);
    }
}

/// Half the width of a disc of radius `radius` in the row `down` from its
/// middle, in whole pixels, 0 past its edge.
fn half(radius: f32, down: f32) -> f32 {
    let square = (radius + 0.5) * (radius + 0.5) - down * down;
    if square <= 0.0 { 0.0 } else { square.sqrt().floor() + 0.5 }
}

/// The disc of `radius` round the pixel `center`, less one of `hole` pixels.
fn ring(d: &mut DrawList, center: Vec2, radius: f32, hole: f32, color: Color) {
    let middle = center.x + 0.5;
    for down in -(radius as i32)..=radius as i32 {
        let (out, open) = (half(radius, down as f32), half(hole, down as f32));
        let y = center.y + down as f32;
        if hole > 0.0 && open > 0.0 {
            span(d, middle - out, middle - open, y, color);
            span(d, middle + open, middle + out, y, color);
        } else {
            span(d, middle - out, middle + out, y, color);
        }
    }
}

/// A box of `color` with an edge of ink round it, `rect` with the edge.
fn plate(d: &mut DrawList, rect: Rect, color: Color) {
    d.rect(rect, INK);
    d.rect(Rect::new(rect.x + 1.0, rect.y + 1.0, rect.w - 2.0, rect.h - 2.0), color);
}

/// The console's wall, open where the porthole is.
fn wall(d: &mut DrawList) {
    let (wide, high) = (CANVAS_W as f32, CANVAS_H as f32);
    let (top, foot) = (PORTHOLE.y - RINGS[0].0, PORTHOLE.y + RINGS[0].0 + 1.0);
    let hull = |d: &mut DrawList, x: f32, y: f32, w: f32, h: f32| {
        d.rect(Rect::new(x, y, w, h), HULL);
    };
    hull(d, 0.0, 0.0, wide, top);
    hull(d, 0.0, foot, wide, high - foot);
    for down in -(RINGS[0].0 as i32)..=RINGS[0].0 as i32 {
        let out = half(RINGS[0].0, down as f32);
        let (y, middle) = (PORTHOLE.y + down as f32, PORTHOLE.x + 0.5);
        span(d, 0.0, middle - out, y, HULL);
        span(d, middle + out, wide, y, HULL);
    }
    for pair in RINGS.windows(2) {
        ring(d, PORTHOLE, pair[0].0, pair[1].0, pair[0].1);
    }
    for (x, y) in BOLTS {
        d.rect(Rect::new(PORTHOLE.x + x - 1.0, PORTHOLE.y + y - 1.0, 3.0, 3.0), INK);
    }

    // The wall's own edges: ink, then rust, then the light along its top.
    for (edge, color) in [(0.0, INK), (1.0, INK), (2.0, HULL_DARK), (3.0, HULL_DARK)] {
        let around = Rect::new(edge, edge, wide - edge * 2.0, high - edge * 2.0);
        d.rect_outline(around, color);
    }
    d.rect(Rect::new(4.0, 4.0, wide - 8.0, 3.0), HULL_LIGHT);
    d.rect(Rect::new(4.0, high - 10.0, wide - 8.0, 6.0), HULL_DARK);
    let mut x = 12.0;
    while x < wide - 4.0 {
        for y in [10.0, 164.0] {
            d.rect(Rect::new(x, y, 3.0, 3.0), HULL_DARK);
            d.rect(Rect::new(x, y, 1.0, 1.0), HULL_LIGHT);
        }
        x += 22.0;
    }
}

/// A dial: half a disc with its last fifth in red, the needle at `share`.
fn dial(d: &mut DrawList, foot: Vec2, name: &str, share: f32, color: Color) {
    let middle = foot.x + 0.5;
    for up in 0..=(DIAL as i32 + 2) {
        let y = foot.y - 1.0 - up as f32;
        let (edge, face) = (half(DIAL + 2.0, up as f32), half(DIAL, up as f32));
        span(d, middle - edge, middle + edge, y, INK);
        span(d, middle - face, middle + face, y, STONE_LIGHT);
        // The red is the first 36 degrees of the turn, near the rim.
        let inner = half(DIAL - 6.0, up as f32).max(up as f32 * 1.376);
        span(d, middle - face, middle - inner, y, RUST_LIGHT);
    }
    let sweep = std::f32::consts::PI - REST * 2.0;
    let hub = vec2(foot.x, foot.y - 1.0);
    let turn = std::f32::consts::PI + REST + sweep * share.clamp(0.0, 1.0);
    let tip = hub + Vec2::from_angle(turn) * (DIAL - 4.0);
    d.line(hub, tip, INK).tag("needle", u32::from(name != "AIR"));
    d.line(hub + vec2(1.0, 0.0), tip + vec2(1.0, 0.0), INK);
    d.rect(Rect::new(foot.x - DIAL - 2.0, foot.y, DIAL * 2.0 + 5.0, 11.0), INK);
    let x = (middle - name.len() as f32 * 4.0 + 1.0).floor();
    d.text(vec2(x, foot.y + 2.0), name, color);
}

/// A row: a switch, its words, and a lamp or what it is set to.
fn switch(d: &mut DrawList, row: &MenuRow) {
    let [x, y, w, h] = row.at;
    let on = row.chosen;
    let (face, lit, dark, ink) = match on {
        true => (SILT_LIGHT, FOAM, SILT, INK),
        false => (ROCK_MID, ROCK_LIGHT, ROCK, FOAM),
    };
    plate(d, Rect::new(x, y, w, h), face);
    let edge = if h >= TALL { 2.0 } else { 1.0 };
    d.rect(Rect::new(x + 1.0, y + 1.0, w - 2.0, edge), lit);
    d.rect(Rect::new(x + 1.0, y + h - 1.0 - edge, w - 2.0, edge), dark);

    // The switch's slot, and its lever up in it or down.
    let inset = if h >= TALL { 6.0 } else { 3.0 };
    let slot = Rect::new(x + 8.0, y + inset, 14.0, h - inset * 2.0);
    let lever = ((slot.h - 4.0) / 2.0).floor().max(1.0);
    let at = if on { slot.y + 2.0 } else { slot.bottom() - 2.0 - lever };
    d.rect(slot, INK);
    let (grip, shine) = if on { (RUST_LIGHT, HULL_LIGHT) } else { (RUST, RUST_LIGHT) };
    d.rect(Rect::new(slot.x + 2.0, at, 10.0, lever), grip);
    d.rect(Rect::new(slot.x + 2.0, at, 10.0, (lever / 4.0).ceil()), shine);

    let words = y + ((h - 8.0) / 2.0).ceil();
    d.text(vec2(x + 34.0, words), row.words.to_uppercase(), ink);
    if let Some(value) = &row.value {
        let value = format!("<{}>", value.to_uppercase());
        d.text(vec2(x + w - 4.0 - value.len() as f32 * 8.0, words), value, ink);
        return;
    }
    let lamp = vec2(x + w - 13.0, y + ((h - 1.0) / 2.0).floor());
    let bulb = ((h - 8.0) / 2.0).floor().clamp(1.0, 4.0);
    ring(d, lamp, bulb + 2.0, 0.0, INK);
    ring(d, lamp, bulb, 0.0, if on { KELP_LIGHT } else { KELP_DARK });
    if bulb > 2.0 {
        let glint = if on { FOAM } else { KELP };
        d.rect(Rect::new(lamp.x - 2.0, lamp.y - 2.0, 2.0, 2.0), glint);
    }
}

pub fn draw(world: &World, menu: &MenuView, d: &mut DrawList) {
    // The sea outside, the sub or the diver in the middle of the porthole, and
    // no more of the room's edge than its rock.
    let cell = world.map.cell_size();
    let room = vec2((world.map.width() * cell.0) as f32, (world.map.height() * cell.1) as f32);
    let at = world.player().map_or(room / 2.0, |(pos, _)| pos);
    let look = vec2(
        at.x.clamp(GLASS, room.x - GLASS - 1.0) - PORTHOLE.x,
        at.y.clamp(GLASS, room.y - GLASS - 1.0) - PORTHOLE.y,
    );
    view::room(world, d, vec2((look.x + 0.5).floor(), (look.y + 0.5).floor()));
    d.camera(vec2(0.0, 0.0));

    wall(d);
    for (foot, ((name, share), color)) in
        DIALS.into_iter().zip(dials(world).into_iter().zip([GLOW, KELP_LIGHT]))
    {
        dial(d, foot, name, share, color);
    }

    plate(d, SCREEN, WATER_2);
    d.rect_outline(Rect::new(SCREEN.x + 1.0, SCREEN.y + 1.0, SCREEN.w - 2.0, SCREEN.h - 2.0), INK);
    let title = menu.title.to_uppercase();
    let depth = format!("{:.1}m", world.readout().depth.max(0.0));
    let room = SCREEN.w - 14.0;
    let (wide, beside) = (title.len() as f32 * 8.0, depth.len() as f32 * 8.0);
    let large = wide * 2.0 <= room;
    let scale = if large { 2 } else { 1 };
    let y = if large { SCREEN.y + 5.0 } else { SCREEN.y + 8.0 };
    d.text_scaled(vec2(SCREEN.x + 9.0, y), title, scale, GLOW);
    if wide * scale as f32 + beside <= room {
        d.text(vec2(SCREEN.right() - 5.0 - beside, SCREEN.y + 9.0), depth, FOAM);
    }

    for row in &menu.rows {
        switch(d, row);
    }

    d.rect(STRIP, INK);
    let words = STRIP.y + 3.0;
    if let Some((note, warns)) = &menu.note {
        let color = if *warns { HULL_LIGHT } else { GLOW };
        d.text(vec2(STRIP.x + 4.0, words), note.to_uppercase(), color);
        return;
    }
    let (dive, sold) = tally(world);
    d.text(vec2(STRIP.x + 6.0, words), dive, FOAM);
    d.text(vec2(STRIP.right() - 3.0 - sold.len() as f32 * 8.0, words), sold, HULL_LIGHT);
}
