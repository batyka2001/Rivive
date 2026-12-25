use super::*;
use crate::{
    Input, PredictionOptions,
    map::Map,
    physics::{PreInputs, Prediction, Tuning},
};

fn frame(tick: i32) -> Snapshot {
    let mut s = Snapshot {
        tick,
        ..Default::default()
    };
    s.items.insert(PLAYER_INFO << 16, vec![1, 0, 0, 0, 0]);
    s.items.insert(
        0x4000,
        DDNET_CHARACTER
            .as_bytes()
            .as_chunks::<4>()
            .0
            .iter()
            .copied()
            .map(i32::from_be_bytes)
            .collect(),
    );
    for id in 0..4 {
        let mut c = vec![0; 22];
        c[1] = 100 + id * 130;
        c[2] = 100;
        c[8] = -1;
        s.items.insert((CHARACTER << 16) | id, c);
        s.items.insert((0x4000 << 16) | id, vec![0, 0, 2, 0, id]);
    }
    s
}
fn tee(s: &mut Snapshot, id: i32) -> &mut [i32] {
    s.items.get_mut(&((CHARACTER << 16) | id)).unwrap()
}
fn ext(s: &mut Snapshot, id: i32) -> &mut [i32] {
    s.items.get_mut(&((0x4000 << 16) | id)).unwrap()
}
fn map() -> Map {
    Map {
        width: 20,
        height: 20,
        tiles: vec![0; 400],
        ..Default::default()
    }
}
fn opts(mode: i32) -> PredictionOptions {
    let mut o = PredictionOptions::default();
    o.set("cl_antiping_players", mode).unwrap();
    o
}
fn predicts(
    s: &Snapshot,
    pre: &PreInputs,
    options: PredictionOptions,
    inputs: &VecDeque<(i32, Input)>,
) -> [bool; 3] {
    let p = Prediction::new(
        &map(),
        &Tuning::default(),
        s,
        &[0; 128],
        inputs,
        pre,
        options,
    );
    [1, 2, 3].map(|id| p.interacts(id))
}
fn accept(
    h: &mut History,
    pre: &mut PreInputs,
    s: Snapshot,
    options: PredictionOptions,
    inputs: &VecDeque<(i32, Input)>,
) -> [bool; 3] {
    h.frames.push_back(s);
    pre.confirm_contacts(h, &map(), &Tuning::default(), &[0; 128], inputs, options);
    let s = h.latest().unwrap();
    pre.advance(s, None);
    predicts(s, pre, options, &VecDeque::new())
}

#[test]
fn dynamic_hook_chain_and_resets() {
    let mut h = History::default();
    let mut pre = PreInputs::default();
    let mut push = |s| accept(&mut h, &mut pre, s, opts(2), &VecDeque::new());
    let none = [false; 3];
    assert_eq!(push(frame(10)), none);
    let mut s = frame(12);
    for id in 0..=1 {
        tee(&mut s, id)[8..10].copy_from_slice(&[id + 1, 5]);
    }
    assert_eq!(push(s), [true, true, false]);
    assert_eq!(push(frame(14)), [true, true, false]);
    let mut s = frame(16);
    tee(&mut s, 1)[6] = 1;
    tee(&mut s, 3)[8..10].copy_from_slice(&[2, 5]);
    assert_eq!(push(s), none);
    let mut s = frame(18);
    tee(&mut s, 0)[8..10].copy_from_slice(&[2, 5]);
    assert_eq!(push(s), [false, true, false]);
    let mut s = frame(20);
    tee(&mut s, 2)[9] = 5;
    assert_eq!(push(s), none);
    let mut s = frame(22);
    tee(&mut s, 0)[8..10].copy_from_slice(&[2, 5]);
    assert_eq!(push(s), [false, true, false]);
    let mut s = frame(24);
    tee(&mut s, 2)[7] = 3;
    assert_eq!(push(s), none);
}

#[test]
fn dynamic_collision_uses_real_impulse_and_excludes_future_input() {
    let mut s = frame(10);
    tee(&mut s, 1)[1] = 132;
    tee(&mut s, 2)[1] = 164;
    let inputs = [(11, Input::default())].into();
    let check = |s: &Snapshot| predicts(s, &PreInputs::default(), opts(2), &inputs);
    assert_eq!(check(&s), [true, true, false]);
    ext(&mut s, 1)[0] = 4;
    assert_eq!(check(&s), [false; 3]);
    ext(&mut s, 1)[0] = 0;
    ext(&mut s, 0)[1] = 100;
    assert_eq!(check(&s), [false; 3]);
    ext(&mut s, 0)[1] = 0;
    tee(&mut s, 1)[1] = 100;
    assert_eq!(check(&s), [false; 3]);
    let inputs = [
        (10, Input::default()),
        (
            13,
            Input {
                hook: true,
                target: [100, 0],
                ..Default::default()
            },
        ),
        (
            15,
            Input {
                hook: true,
                target: [100, 0],
                ..Default::default()
            },
        ),
    ]
    .into();
    let mut h = History::default();
    let mut pre = PreInputs::default();
    assert!(predicts(&frame(10), &pre, opts(2), &inputs)[0]);
    for tick in [10, 12] {
        assert_eq!(
            accept(&mut h, &mut pre, frame(tick), opts(2), &inputs),
            [false; 3]
        );
    }
    assert!(accept(&mut h, &mut pre, frame(15), opts(2), &inputs)[0]);
    assert!(!accept(&mut h, &mut pre, frame(50), opts(2), &inputs)[0]);
}

#[test]
fn dynamic_freeze_requires_server_confirmation_and_prediction() {
    let mut s = frame(10);
    ext(&mut s, 1)[1] = 90;
    ext(&mut s, 2)[1] = -1;
    let check = |o| predicts(&s, &PreInputs::default(), o, &VecDeque::new());
    assert_eq!(check(opts(2)), [false; 3]);
    assert_eq!(check(opts(3)), [true, true, false]);
    let mut off = opts(3);
    off.set("cl_predict_freeze", 0).unwrap();
    assert_eq!(check(off), [false; 3]);
    let mut h = History::default();
    let mut pre = PreInputs::default();
    accept(&mut h, &mut pre, s.clone(), opts(3), &VecDeque::new());
    s.tick += 2;
    tee(&mut s, 1)[6] = 1;
    tee(&mut s, 3)[8..10].copy_from_slice(&[2, 5]);
    assert_eq!(
        accept(&mut h, &mut pre, s, opts(3), &VecDeque::new()),
        [true, true, false]
    );
}

#[test]
fn dynamic_partner_clears_on_disconnect_and_despawn() {
    let mut pre = PreInputs::default();
    let inputs = [(10, Input::default()), (11, Input::default())].into();
    let mut s = frame(10);
    assert!(pre.share(10, 1, &inputs));
    assert_eq!(predicts(&s, &pre, opts(2), &inputs), [true, false, false]);
    assert!(pre.forget_partner());
    assert!(pre.get(11, 1).is_none());
    assert_eq!(predicts(&s, &pre, opts(2), &inputs), [false; 3]);
    assert!(pre.share(10, 1, &inputs));
    s.items.remove(&((CHARACTER << 16) | 1));
    pre.advance(&s, None);
    assert_eq!(predicts(&frame(12), &pre, opts(3), &inputs), [false; 3]);
}

#[test]
fn ninja_hit_history_keeps_only_targets_reached_by_the_snapshot() {
    for mode in [1, 2, 3] {
        let options = opts(mode);
        let mut h = History::default();
        let mut pre = PreInputs::default();
        let mut start = frame(100);
        tee(&mut start, 0)[19] = 5;
        ext(&mut start, 0)[0] = (35 << 14) | 4;
        tee(&mut start, 1)[1] = 145;
        let mut next = start.clone();
        let input = Input {
            fire: 1,
            target: [100, 0],
            ..Default::default()
        };
        let inputs: VecDeque<_> = (100..=109)
            .map(|tick| (tick, if tick == 100 { Input::default() } else { input }))
            .collect();
        accept(&mut h, &mut pre, start, options, &inputs);
        let replay = |s: &Snapshot, pre: &PreInputs| {
            Prediction::new(
                &map(),
                &Tuning::default(),
                s,
                &[0; 128],
                &inputs,
                pre,
                options,
            )
        };
        let preview = replay(h.latest().unwrap(), &pre);
        let hits = |world: &Prediction| {
            world
                .weapon_cues()
                .iter()
                .filter(|cue| cue.sound == 7)
                .map(|cue| cue.tick)
                .collect::<Vec<_>>()
        };
        assert_eq!(hits(&preview), [101, 106, 108]);

        next.tick = 102;
        tee(&mut next, 0)[1] = 200;
        tee(&mut next, 0)[21] = 100;
        // A correction puts the first victim in reach again, and moves the
        // last one out of reach. The second player still needs a future hit.
        tee(&mut next, 1)[1] = 245;
        tee(&mut next, 3)[1] = 610;
        h.frames.push_back(next);
        pre.confirm_contacts(&h, &map(), &Tuning::default(), &[0; 128], &inputs, options);
        let current = h.latest().unwrap();
        pre.advance(current, Some(&preview));
        let world = replay(current, &pre);
        assert_eq!(hits(&world), [106]);
        if mode >= 2 {
            assert!(world.interacts(1) && world.interacts(2) && !world.interacts(3));
        }
    }
}

#[test]
fn hammer_contact_survives_snapshot_without_repeating_impulse() {
    let mut s = frame(102);
    tee(&mut s, 0)[21] = 100;
    tee(&mut s, 1)[1] = 148;
    s.items.insert(16 << 16, vec![134, 100]);
    let mut pre = PreInputs::default();
    pre.advance(&s, None);
    s.items.remove(&(16 << 16));
    s.tick = 108;
    pre.advance(&s, None);
    let swing = |tick, pre: &PreInputs| {
        let input = Input {
            fire: 1,
            target: [100, 0],
            ..Default::default()
        };
        let inputs = [(108, Input::default()), (tick, input)].into();
        let world = Prediction::new(
            &map(),
            &Tuning::default(),
            &s,
            &[0; 128],
            &inputs,
            pre,
            opts(1),
        );
        world.weapon_cues().iter().any(|c| c.sound == 4)
    };
    assert!(swing(109, &PreInputs::default()));
    assert!(!swing(109, &pre));
    assert!(swing(117, &pre));
}

#[test]
fn local_partner_ignores_remote_prediction_limit() {
    let s = frame(100);
    let mut pre = PreInputs::default();
    let mut options = opts(1);
    options.set("cl_antiping_limit", 200).unwrap();
    let inputs: VecDeque<_> = (100..=107)
        .map(|tick| {
            (
                tick,
                Input {
                    direction: 1,
                    ..Default::default()
                },
            )
        })
        .collect();
    assert!(pre.share(100, 1, &inputs));
    let world = Prediction::new(
        &map(),
        &Tuning::default(),
        &s,
        &[0; 128],
        &inputs,
        &pre,
        options,
    );
    assert_eq!(
        world.visual(1).unwrap().position,
        world.pose(1).unwrap().position
    );
    assert_ne!(
        world.visual(2).unwrap().position,
        world.pose(2).unwrap().position
    );
}
