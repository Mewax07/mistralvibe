use mistralvibe::{Level, Rng};

const LEVELS: [Level; 3] = [Level::Rapid, Level::Balanced, Level::Resistant];

#[test]
fn same_seed_repeats_the_stream() {
    for level in LEVELS {
        let mut first = Rng::from_seed(level, [42; 32]);
        let mut second = Rng::from_seed(level, [42; 32]);

        for _ in 0..128 {
            assert_eq!(first.next_u64(), second.next_u64());
        }
    }
}

#[test]
fn levels_produce_different_streams() {
    let streams = LEVELS.map(|level| {
        let mut rng = Rng::from_seed(level, [42; 32]);
        [rng.next_u64(), rng.next_u64(), rng.next_u64()]
    });

    assert_ne!(streams[0], streams[1]);
    assert_ne!(streams[0], streams[2]);
    assert_ne!(streams[1], streams[2]);
}

#[test]
fn fill_bytes_matches_next_u64() {
    for level in LEVELS {
        let mut from_number = Rng::from_seed(level, [9; 32]);
        let mut from_bytes = Rng::from_seed(level, [9; 32]);
        let mut expected = [0; 256];
        for index in 0..32 {
            let bytes = from_number.next_u64().to_le_bytes();
            expected[index * 8..index * 8 + 8].copy_from_slice(&bytes);
        }

        let mut actual = [0; 256];
        from_bytes.fill_bytes(&mut actual);
        assert_eq!(actual, expected);

        let next = from_number.next_u64().to_le_bytes();
        let mut next_bytes = [0; 8];
        from_bytes.fill_bytes(&mut next_bytes);
        assert_eq!(next_bytes, next);
    }
}

#[test]
fn generated_values_stay_in_range() {
    for level in LEVELS {
        let mut rng = Rng::from_seed(level, [11; 32]);

        for _ in 0..1_000 {
            let value = rng.gen_range(1..=6);
            assert!((1..=6).contains(&value));
        }
    }
}

#[test]
fn range_edges_are_supported() {
    for level in LEVELS {
        let mut rng = Rng::from_seed(level, [11; 32]);
        assert_eq!(rng.gen_range(0..=0), 0);
        assert_eq!(rng.gen_range(u64::MAX..=u64::MAX), u64::MAX);

        for span in [2, 3, 6, 7, 255, 256, u64::MAX] {
            let value = rng.gen_range(0..=(span - 1));
            assert!(value < span);
        }
    }
}

#[test]
fn full_range_is_supported() {
    let mut rng = Rng::from_seed(Level::Rapid, [0; 32]);
    let _ = rng.gen_range(0..=u64::MAX);
}

#[cfg(unix)]
#[test]
fn os_entropy_works_for_each_level() {
    for level in LEVELS {
        let mut rng = Rng::from_entropy(level).expect("la source d’entropie doit fonctionner");
        let _ = rng.next_u64();
        assert_eq!(rng.level(), level);
    }
}
