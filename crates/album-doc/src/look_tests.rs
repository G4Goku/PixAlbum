use super::*;

/// An identity LUT of `size`, as a `.cube` text.
fn identity(size: usize) -> String {
    let mut text =
        format!("TITLE \"Id\"\n# test\nDOMAIN_MIN 0 0 0\nDOMAIN_MAX 1 1 1\nLUT_3D_SIZE {size}\n");
    let s = |i: usize| i as f32 / (size - 1) as f32;
    for b in 0..size {
        for g in 0..size {
            for r in 0..size {
                text.push_str(&format!("{} {} {}\n", s(r), s(g), s(b)));
            }
        }
    }
    text
}

#[test]
fn reads_a_cube_in_red_first_order() {
    let lut = parse_cube(&identity(3)).unwrap();
    assert_eq!(lut.size, 3);
    assert_eq!(lut.rgb.len(), 81);
    assert_eq!(lut.at(2, 0, 0), [1.0, 0.0, 0.0]);
    assert_eq!(lut.at(0, 1, 2), [0.0, 0.5, 1.0]);
}

#[test]
fn refuses_what_it_cannot_read() {
    let cases = [
        ("LUT_1D_SIZE 4\n0 0 0\n", "1D"),
        ("LUT_3D_SIZE 1\n0 0 0\n", "from 2 to 64"),
        ("LUT_3D_SIZE 65\n", "from 2 to 64"),
        ("LUT_3D_SIZE 2\n0 0 0\n", "has 8 colours; the file has 1"),
        ("LUT_3D_SIZE 2\nDOMAIN_MAX 2 2 2\n", "0 to 1"),
        ("LUT_3D_SIZE 2\n0 0 x\n", "Line 2"),
        ("0 0 0\n", "no LUT_3D_SIZE"),
    ];
    for (text, says) in cases {
        let e = parse_cube(text).unwrap_err().to_string();
        assert!(e.contains(says), "{text:?}: {e}");
    }
}

#[test]
fn the_built_in_looks_read_and_match_their_index() {
    let looks = builtin_looks();
    assert_eq!(
        looks.iter().map(|l| l.id.as_str()).collect::<Vec<_>>(),
        FILES.iter().map(|(id, _)| *id).collect::<Vec<_>>()
    );
    for look in looks {
        let lut = builtin_lut(&look.id).unwrap();
        assert_eq!(lut.size, 17, "{}", look.id);
        assert!(lut.rgb.iter().all(|v| (0.0..=1.0).contains(v)));
        check_look_id(&look.id).unwrap();
    }
    assert!(builtin_lut("no-such-look").is_none());
    let sepia = builtin_lut("sepia").unwrap();
    assert_eq!(sepia.at(0, 0, 0), [0.0, 0.0, 0.0], "black stays black");
    assert_eq!(sepia.at(16, 16, 16), [1.0, 1.0, 1.0], "white stays white");
}

#[test]
fn look_ids_are_slugs() {
    for ok in ["warm-film", "my-look-2"] {
        check_look_id(ok).unwrap();
    }
    for bad in ["", "Warm", "a b", "../x", &"x".repeat(65)] {
        assert!(check_look_id(bad).is_err(), "{bad}");
    }
}
