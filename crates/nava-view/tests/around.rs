//! The whole circle round the hero in one picture.

use nava_scene::Dir8;
use nava_view::{sketch, Assets, Canvas, View};

const W: usize = 640;
const H: usize = 120;
const ROOM: &str = "map\n#########\n#.......#\n#.......#\n#.......#\n#...@...#\n#.......#\n\
                    #.......#\n#.......#\n#########\nend\nstatus Dlvl:1\n";

/// One view for a whole test: its art takes long to make.
fn draw(view: &mut View, sketched: &str, facing: Dir8) -> Vec<u8> {
    view.reset();
    view.take(sketch::parse(sketched).unwrap()).unwrap();
    view.set_facing(facing);
    let mut px = vec![0; W * H];
    view.render_around(&mut Canvas {
        width: W,
        height: H,
        pixels: &mut px,
    });
    px
}

/// The rows between the names of the ways and the mark of what is ahead.
const WORLD: std::ops::RangeInclusive<usize> = 20..=H - 12;

/// The middle of the columns where two pictures differ.
fn differ_at(a: &[u8], b: &[u8]) -> usize {
    let differs = |x: &usize| WORLD.clone().any(|y| a[y * W + x] != b[y * W + x]);
    let at: Vec<usize> = (0..W).filter(differs).collect();
    at[at.len() / 2]
}

/// Whatever side a creature is on, it is in the picture, and where: ahead in
/// the middle, to the right of that what is to the hero's right.
#[test]
fn a_creature_on_any_side_is_seen() {
    let mut v = View::new(Assets::builtin());
    let facings = [Dir8::N, Dir8::E, Dir8::SW];
    let empty = facings.map(|f| draw(&mut v, ROOM, f));
    for (i, d) in Dir8::ALL.into_iter().enumerate() {
        let (dx, dy) = d.delta();
        let gnome = format!("{ROOM}mon {} {} mon:gnome G 11\n", 4 + 2 * dx, 4 + 2 * dy);
        for (facing, empty) in facings.into_iter().zip(&empty) {
            let at = differ_at(empty, &draw(&mut v, &gnome, facing));
            let ahead = Dir8::ALL.iter().position(|f| *f == facing).unwrap();
            let want = (W / 2 + (i + 8 - ahead) % 8 * W / 8) % W;
            // Behind the hero it is half at each end.
            let off = at.abs_diff(want).min(W - at.abs_diff(want));
            assert!(
                off <= 6 || want == 0,
                "{d:?} from {facing:?}: {at}, not {want}"
            );
        }
    }
}

/// A turn only rolls the picture along: nothing is seen that was not before.
#[test]
fn a_turn_rolls_the_picture() {
    let mut v = View::new(Assets::builtin());
    let (n, ne) = (draw(&mut v, ROOM, Dir8::N), draw(&mut v, ROOM, Dir8::NE));
    let (mut same, mut all) = (0, 0);
    for y in WORLD {
        for x in 0..W {
            all += 1;
            same += (ne[y * W + x] == n[y * W + (x + W / 8) % W]) as usize;
        }
    }
    assert!(same * 100 >= all * 98, "{same} of {all}");
}

/// A picture too narrow for its strips is left alone.
#[test]
fn a_tiny_picture_is_no_panic() {
    let mut view = View::new(Assets::builtin());
    view.take(sketch::parse(ROOM).unwrap()).unwrap();
    for (width, height) in [(0, 0), (7, 7), (127, 40), (128, 8), (131, 9)] {
        view.render_around(&mut Canvas {
            width,
            height,
            pixels: &mut vec![0; width * height],
        });
    }
}
