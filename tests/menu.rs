//! The menu Esc opens, the sub's console (the engine's A201).

mod common;

use common::{play, tuning};
use engine::assets::Assets;
use engine::prelude::*;
use reclaimer::{World, menu};

fn drawn(world: &World, view: &MenuView) -> DrawList {
    let mut d = DrawList::new();
    world.draw_menu(0, view, &mut d);
    d
}

/// Every word drawn, and the box its letters fill.
fn words(d: &DrawList) -> Vec<(String, Rect)> {
    (d.commands().iter())
        .filter_map(|command| match &command.op {
            Op::Text { pos, text, scale, .. } => {
                let scale = *scale as f32;
                // The last column of a letter is its gap.
                let wide = (text.len() as f32 * 8.0 - 1.0) * scale;
                Some((text.clone(), Rect::new(pos.x, pos.y, wide, 7.0 * scale)))
            }
            _ => None,
        })
        .collect()
}

#[test]
fn every_word_is_on_its_plate_with_any_number_of_rows() {
    let (world, _) = play(tuning("dive"), "wait:5");
    let rows = World::MENU.rows.unwrap();
    for count in 1..=8 {
        for (title, note) in [
            ("Paused", None),
            ("Settings", Some(("Unsaved play is lost".to_string(), true))),
            ("The match goes on", Some(("Saved".to_string(), false))),
        ] {
            let all = (0..count)
                .map(|row| match row {
                    1 => ("Effects".to_string(), Some("off".to_string())),
                    _ => ("Quit to title".to_string(), None),
                })
                .collect();
            let view = menu_view(&rows, title, all, 0, note.clone());
            let all = words(&drawn(&world, &view));
            for (text, at) in &all {
                let plates = [menu::SCREEN, menu::STRIP];
                let on_row = (view.rows.iter()).any(|row| {
                    let [x, y, w, h] = row.at;
                    Rect::new(x, y, w, h).contains_rect(*at)
                });
                let on_dial = at.y > 148.0 && at.right() < menu::STRIP.x;
                let on = on_row || on_dial || plates.iter().any(|plate| plate.contains_rect(*at));
                assert!(on, "{count} rows, {title}: `{text}` is off its plate at {at:?}");
                for (other, beside) in &all {
                    let same = text == other && at == beside;
                    assert!(same || !at.overlaps(*beside), "`{text}` is over `{other}`");
                }
            }
            if let Some((note, _)) = note {
                assert!(all.iter().any(|(text, _)| *text == note.to_uppercase()));
            }
        }
    }
}

/// The porthole looks out on the sub, and on the diver once it is out.
#[test]
fn the_porthole_has_the_player_in_it_and_the_wall_is_whole() {
    for (start, sprite) in [("dive", "sub"), ("shaft", "sub"), ("reef", "diver")] {
        let (world, _) = play(tuning(start), "wait:5");
        let view = menu_of(&world, 0, false).unwrap();
        let d = drawn(&world, &view);
        assert!(d.tagged(sprite).next().is_some(), "{start} draws no {sprite}");
        let camera = (d.commands().iter()).find_map(|command| match command.op {
            Op::Camera { pos } => Some(pos),
            _ => None,
        });
        let seen = world.player().unwrap().0 - camera.unwrap();
        let apart = seen.distance(menu::PORTHOLE);
        assert!(apart < menu::GLASS, "{start}: the {sprite} is {apart} from the middle");

        // Two frames that differ all over differ under the menu nowhere, so
        // the console and its sea cover the whole canvas.
        let assets = Assets::of::<World>().unwrap();
        let over = |ground: Color| {
            let mut under = DrawList::new();
            under.clear(ground);
            world.draw_menu(0, &view, &mut under);
            rasterize_at(&under, assets, World::CANVAS_SIZE, Overlay::Off)
        };
        let (dark, light) = (over(Color::BLACK), over(Color::WHITE));
        for (x, y) in (0..180).flat_map(|y| (0..320).map(move |x| (x, y))) {
            assert_eq!(dark.pixel(x, y), light.pixel(x, y), "{start}: {x},{y} is open");
        }
    }
}

#[test]
fn the_dials_and_the_strip_are_the_dives_own() {
    let (mut world, _) = play(tuning("dive"), "right:60");
    let now = world.readout();
    assert_eq!(menu::dials(&world), [("AIR", now.air), ("HULL", now.hull)]);
    assert!(now.air < 1.0, "the thrust spent some air");
    world.career.dives = 6;
    world.career.bank = 860;
    assert_eq!(menu::tally(&world), ("DIVE 7".to_string(), "BANK $860".to_string()));

    let (diver, _) = play(tuning("reef"), "wait:5");
    assert_eq!(menu::dials(&diver).map(|(name, _)| name), ["AIR", "DIVER"]);
}

#[test]
fn a_needle_goes_from_left_to_right_as_its_share_does() {
    let (mut world, _) = play(tuning("dive"), "wait:5");
    let tank = world.tuning.dive.tank;
    let view = menu_of(&world, 0, false).unwrap();
    let mut last = 0.0;
    for share in [0.0, 0.25, 0.5, 0.75, 1.0] {
        world.dive.air = tank * share;
        let d = drawn(&world, &view);
        let needle = (d.commands().iter())
            .find(|command| command.tag.as_ref().is_some_and(|tag| tag.kind == "needle"));
        let Op::Line { a, b, .. } = needle.unwrap().op else { panic!("a needle is a line") };
        assert!(b.x > last && b.y < a.y, "at {share} the tip is at {b:?}");
        last = b.x;
    }
}
