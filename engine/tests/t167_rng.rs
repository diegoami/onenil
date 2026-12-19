//! [designed: T167] GameRng: F175's range, the seed advanced in the image, the draw trace.
use onenil_engine::rng::{next_seed, GameRng, ENGINE_SEED};

fn image(seed: u16) -> Vec<u8> {
    let mut image = vec![0u8; 0x10000];
    GameRng::engine().set_seed(image.as_mut_slice(), seed);
    image
}

#[test]
fn draws_range_over_one_to_n_never_zero() {
    // [confirmed: F175] random(n) is 1 ..= n.
    let mut rng = GameRng::engine();
    for n in [1u16, 2, 3, 100, 32767, 65535] {
        let mut img = image(7);
        let mut seen_max = 0;
        for _ in 0..4000 {
            let v = rng.draw(img.as_mut_slice(), n, "t");
            assert!((1..=n).contains(&v), "n={n} v={v}");
            seen_max = seen_max.max(v);
        }
        if n <= 3 {
            assert_eq!(seen_max, n, "the top of the range is reached");
        }
    }
}

#[test]
fn n_one_is_always_one_and_n_zero_is_the_routines_edge() {
    let mut rng = GameRng::engine();
    let mut img = image(0xFFFF);
    for _ in 0..50 {
        assert_eq!(rng.draw(img.as_mut_slice(), 1, "t"), 1);
    }
    // mul by 0, then `inc dx`: 1, and the seed still steps.
    let before = rng.seed(img.as_slice());
    assert_eq!(rng.draw(img.as_mut_slice(), 0, "t"), 1);
    assert_eq!(rng.seed(img.as_slice()), next_seed(before));
}

#[test]
fn the_seed_advances_in_the_image_and_nowhere_else() {
    let mut img = image(0);
    let mut rng = GameRng::engine();
    let other = img.clone();
    rng.draw(img.as_mut_slice(), 10, "t");
    // [confirmed: F02] 0 * 0x7ABD + 0x1B0F.
    assert_eq!(&img[ENGINE_SEED..ENGINE_SEED + 2], &0x1B0Fu16.to_le_bytes());
    let mut expected = other;
    expected[ENGINE_SEED..ENGINE_SEED + 2].copy_from_slice(&0x1B0Fu16.to_le_bytes());
    assert_eq!(img, expected);
}

#[test]
fn the_seed_wraps_at_sixteen_bits() {
    assert_eq!(
        next_seed(0xFFFF),
        0xFFFFu16.wrapping_mul(0x7ABD).wrapping_add(0x1B0F)
    );
    assert_eq!(next_seed(0xFFFF), 0xA052);
}

#[test]
fn the_trace_records_index_site_n_value_when_attached() {
    let mut img = image(1);
    let mut rng = GameRng::engine();
    assert!(rng.take_trace().is_none());
    rng.draw(img.as_mut_slice(), 5, "untraced");
    rng.attach_trace();
    let a = rng.draw(img.as_mut_slice(), 5, "0AB9:5190");
    let b = rng.draw(img.as_mut_slice(), 2, "0AB9:5191");
    let trace = rng.take_trace().unwrap();
    assert_eq!(trace.len(), 2);
    assert_eq!(
        (
            trace[0].index,
            trace[0].site.as_str(),
            trace[0].n,
            trace[0].value
        ),
        (1, "0AB9:5190", 5, a)
    );
    assert_eq!(
        (
            trace[1].index,
            trace[1].site.as_str(),
            trace[1].n,
            trace[1].value
        ),
        (2, "0AB9:5191", 2, b)
    );
    assert_eq!(trace[1].seed_before, trace[0].seed_after);
    assert_eq!(rng.draw_count(), 3);
    assert!(rng.take_trace().unwrap().is_empty());
}

#[test]
fn coin_and_chance_are_draws_equal_to_one() {
    let mut a = image(123);
    let mut b = image(123);
    let mut ra = GameRng::engine();
    let mut rb = GameRng::engine();
    for _ in 0..200 {
        assert_eq!(
            ra.coin(a.as_mut_slice(), "c"),
            rb.draw(b.as_mut_slice(), 2, "c") == 1
        );
        assert_eq!(
            ra.chance(a.as_mut_slice(), 7, "c"),
            rb.draw(b.as_mut_slice(), 7, "c") == 1
        );
    }
}
