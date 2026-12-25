//! Input and output of the supplied CCharacterCore::Tick(true), Move(),
//! Quantize() and Write(). See docs/PORT.md for the fixture setup.
use super::*;
#[test]
fn ddnet_core_trace() {
    let mut map = Map {
        width: 32,
        height: 20,
        tiles: vec![0; 640],
        ..Default::default()
    };
    for (i, tile) in map.tiles.iter_mut().enumerate() {
        let (x, y) = (i % 32, i / 32);
        *tile = u8::from(x == 0 || x == 31 || y == 0 || y >= 17 || (x == 21 && y > 9));
    }
    let tune = Tuning::default();
    let mut start = [0; 22];
    start[1] = 320;
    start[2] = 529;
    start[8] = -1;
    let mut b = Body::read(&start);
    let mut counts = [0usize; 12];
    let mut failures = [0; 12];
    for line in include_str!("../../tests/fixtures/ddnet_core_81a2cb137.txt").lines() {
        let row: Vec<i32> = line
            .split_ascii_whitespace()
            .map(|s| s.parse().unwrap())
            .collect();
        let case = row[0] as usize;
        assert_eq!(row[1] as usize, counts[case]);
        counts[case] += 1;
        if row[1] == 0 {
            b = Body::read(&start);
            if case >= 6 {
                b.y = 270.;
                b.vx = (7 * (case as i32 - 9)) as f32;
                b.vy = (2 * (case as i32 - 8)) as f32;
            }
            map.tiles[16 * 32] = if case == 5 { 3 } else { 1 };
        }
        let input = Input {
            direction: row[2],
            jump: row[3] != 0,
            hook: row[4] != 0,
            target: [row[5], row[6]],
            ..Input::default()
        };
        b.tick = row[1];
        b.step(&map, &tune, Some(input), &[]);
        let actual = [
            b.x as i32,
            b.y as i32,
            (b.vx * 256.).round() as i32,
            (b.vy * 256.).round() as i32,
            b.jumped,
            b.hook.state,
            b.hook.pos[0].round() as i32,
            b.hook.pos[1].round() as i32,
            (b.hook.dir[0] * 256.).round() as i32,
            (b.hook.dir[1] * 256.).round() as i32,
        ];
        if actual != row[7..] {
            if failures[case] < 2 {
                eprintln!(
                    "case {case} tick {}: {actual:?} expected {:?}",
                    row[1],
                    &row[7..]
                );
            }
            failures[case] += 1;
        }
    }
    assert_eq!(counts, [120; 12]);
    assert_eq!(failures, [0; 12]);
}
