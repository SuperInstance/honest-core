//! Places: addresses, the W1 room rule and the autonomy ladder.
use honest_core::{visible_to, Act, Address, Autonomy, Visibility};

#[test]
fn addresses() {
    for ok in [
        "cs/hq/cashtown",
        "thor/cam-0",
        "stage/director",
        "a",
        "x.y_z-1/2",
    ] {
        assert!(Address::new(ok).is_ok(), "{ok}");
    }
    for bad in ["", "/a", "a/", "a//b", "A/b", "a b", "ä"] {
        assert!(Address::new(bad).is_err(), "{bad:?}");
    }
    let hq = Address::new("cs/hq").unwrap();
    assert!(Address::new("cs/hq/cashtown").unwrap().within(&hq));
    assert!(hq.within(&hq));
    assert!(!Address::new("cs/hqx").unwrap().within(&hq));
}

#[test]
fn talk_stays_in_its_room() {
    let hq = Address::new("cs/hq/cashtown").unwrap();
    let ridge = Address::new("cs/ridge/west-of-town").unwrap();
    assert!(visible_to(&hq, Visibility::Room, "lee", &hq));
    assert!(
        !visible_to(&hq, Visibility::Room, "lee", &ridge),
        "Lee on the ridge does not see the HQ's notes"
    );
    assert!(visible_to(&hq, Visibility::Seat("lee"), "lee", &hq));
    assert!(
        !visible_to(&hq, Visibility::Seat("longstreet"), "lee", &hq),
        "another seat's whisper"
    );
    assert!(
        !visible_to(&hq, Visibility::Director, "lee", &hq),
        "director lines reach no seat"
    );
}

#[test]
fn the_ladder() {
    use Act::*;
    let table = [
        // (rung, respond prompted, respond unprompted, start, leave prompted, leave unprompted)
        (Autonomy::Fixture, true, false, false, true, false),
        (Autonomy::Shopkeeper, true, false, false, false, false),
        (Autonomy::Guard, true, false, true, false, false),
        (Autonomy::Tutor, true, true, true, true, true),
        (Autonomy::Officer, true, true, true, true, true),
    ];
    for (r, rp, ru, st, lp, lu) in table {
        assert_eq!(r.permits(Respond, true), rp, "{r:?}");
        assert_eq!(r.permits(Respond, false), ru, "{r:?}");
        assert_eq!(r.permits(Start, false), st, "{r:?}");
        assert_eq!(r.permits(LeaveRoom, true), lp, "{r:?}");
        assert_eq!(r.permits(LeaveRoom, false), lu, "{r:?}");
        assert_eq!(Autonomy::from_code(r.code()), Some(r));
    }
    // a rung is a promise about what an NPC may start: unprompted, a higher
    // rung permits everything a lower one does. (Prompted, a fixture may carry
    // what it was handed out of its room, which a shopkeeper never does.)
    for w in Autonomy::ALL.windows(2) {
        for act in [Respond, Start, LeaveRoom] {
            assert!(
                !w[0].permits(act, false) || w[1].permits(act, false),
                "{:?} -> {:?}",
                w[0],
                w[1]
            );
        }
    }
    assert_eq!(
        Autonomy::Shopkeeper.check(Start, false).code(),
        "REFUSE-RUNG"
    );
}
