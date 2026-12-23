use super::*;
use crate::test_photos::{at, seeded};

fn id(conn: &Connection, name: &str) -> i64 {
    conn.query_row("SELECT id FROM photos WHERE name = ?1", [name], |r| {
        r.get(0)
    })
    .unwrap()
}

fn taken(conn: &Connection, name: &str) -> Option<i64> {
    conn.query_row("SELECT taken_ms FROM photos WHERE name = ?1", [name], |r| {
        r.get(0)
    })
    .unwrap()
}

#[test]
fn lists_cameras_with_counts_and_times() {
    let catalog = seeded();
    let cameras = list_cameras(catalog.conn()).unwrap();
    let names: Vec<_> = cameras
        .iter()
        .map(|c| (c.name.as_str(), c.photos))
        .collect();
    assert_eq!(names, [("Nikon Z 6", 2), ("Canon EOS R6", 1)]);
    assert_eq!(cameras[0].first.as_deref(), Some("2026-12-20 16:30:00"));
    assert_eq!(cameras[0].last.as_deref(), Some("2026-12-20 18:45:00"));
    assert_eq!(cameras[0].offset_s, 0);
}

#[test]
fn matching_a_moment_shifts_the_other_camera() {
    let mut catalog = seeded();
    let conn = catalog.conn();
    // The Canon's clock is 8 hours ahead: its 00:30 is the Nikon's 16:30.
    let shift = match_moment(conn, id(conn, "IMG_0401.jpg"), id(conn, "DSC_1000.jpg")).unwrap();
    assert_eq!(shift.camera, "Canon EOS R6");
    assert_eq!(
        (shift.offset_s, shift.change_s, shift.photos),
        (-8 * 3600, -8 * 3600, 1)
    );
    assert_eq!(
        shift.message(),
        "Shifted Canon EOS R6 by -8:00:00 (1 photo)"
    );

    let moved = set_camera_offset(catalog.conn_mut(), &shift.key, shift.offset_ms).unwrap();
    assert_eq!(moved, 1);
    let conn = catalog.conn();
    assert_eq!(taken(conn, "DSC_1000.jpg"), Some(at(2026, 12, 20, 16, 30)));
    // The kept camera and photos without a camera do not move.
    assert_eq!(taken(conn, "IMG_0401.jpg"), Some(at(2026, 12, 20, 16, 30)));
    assert_eq!(taken(conn, "DSC_1001.jpg"), None);

    // Matching again from the new state changes nothing more.
    let again = match_moment(conn, id(conn, "IMG_0401.jpg"), id(conn, "DSC_1000.jpg")).unwrap();
    assert_eq!((again.offset_s, again.change_s), (-8 * 3600, 0));

    // Back to the camera's own clock.
    set_camera_offset(catalog.conn_mut(), &shift.key, 0).unwrap();
    assert_eq!(
        taken(catalog.conn(), "DSC_1000.jpg"),
        Some(at(2026, 12, 21, 0, 30))
    );
}

#[test]
fn refuses_pairs_that_cannot_be_lined_up() {
    let catalog = seeded();
    let conn = catalog.conn();
    let same = match_moment(conn, id(conn, "IMG_0401.jpg"), id(conn, "IMG_0402.jpg"));
    assert!(same.unwrap_err().to_string().contains("same camera"));
    let no_camera = match_moment(conn, id(conn, "IMG_0401.jpg"), id(conn, "DSC_1001.jpg"));
    assert!(
        no_camera
            .unwrap_err()
            .to_string()
            .contains("camera details")
    );
    assert!(matches!(
        match_moment(conn, 9999, id(conn, "DSC_1000.jpg")),
        Err(CatalogError::IdRange(9999))
    ));
}

#[test]
fn refuses_unknown_cameras_and_huge_shifts() {
    let mut catalog = seeded();
    let conn = catalog.conn_mut();
    assert!(set_camera_offset(conn, "nope||", 0).is_err());
    assert!(set_camera_offset(conn, "canon|eos r6|", MAX_OFFSET_MS + 1).is_err());
}

#[test]
fn tells_apart_two_bodies_of_one_model() {
    let info = |key: &str| CameraInfo {
        key: key.into(),
        name: "Nikon Z 6".into(),
        photos: 1,
        offset_s: 0,
        first: None,
        last: None,
    };
    let named = tell_apart(vec![(info("a"), Some("6012345".into())), (info("b"), None)]);
    assert_eq!(named[0].name, "Nikon Z 6 (…2345)");
    assert_eq!(named[1].name, "Nikon Z 6 (2)");
}

#[test]
fn formats_offsets() {
    assert_eq!(format_offset(192_000), "+0:03:12");
    assert_eq!(format_offset(-8 * 3_600_000), "-8:00:00");
    assert_eq!(format_offset(0), "+0:00:00");
    assert_eq!(format_offset((49 * 3600 + 5) * 1000), "+2d 1:00:05");
}
