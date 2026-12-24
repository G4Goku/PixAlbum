use super::*;
use crate::test_photos::seeded;

fn id(conn: &Connection, name: &str) -> i64 {
    conn.query_row("SELECT id FROM photos WHERE name = ?1", [name], |r| {
        r.get(0)
    })
    .unwrap()
}

#[test]
fn lists_files_and_tracks_missing_ones() {
    let mut catalog = seeded();
    let files = photo_files(catalog.conn()).unwrap();
    assert_eq!(files.len(), 4);
    let dsc = files.iter().find(|f| f.name == "DSC_1001.jpg").unwrap();
    assert!(dsc.missing);
    assert_eq!(
        dsc.path(),
        Path::new("D:/Shoots/Wedding").join("DSC_1001.jpg")
    );
    assert_eq!(missing_count(catalog.conn()).unwrap(), 1);

    let a = id(catalog.conn(), "IMG_0401.jpg");
    set_missing(catalog.conn_mut(), &[a], &[dsc.id]).unwrap();
    let missing = missing_photos(catalog.conn()).unwrap();
    assert_eq!(missing.len(), 1);
    assert_eq!(
        (missing[0].id, missing[0].size, missing[0].fp.as_str()),
        (a, 1000, "a1")
    );
}

#[test]
fn relinks_to_new_folders_and_names() {
    let mut catalog = seeded();
    let dsc = id(catalog.conn(), "DSC_1001.jpg");
    let moved = relink_photos(
        catalog.conn_mut(),
        &[(dsc, PathBuf::from("E:/Backup/Wedding/renamed.jpg"))],
    )
    .unwrap();
    assert_eq!(moved, 1);
    let files = photo_files(catalog.conn()).unwrap();
    let f = files.iter().find(|f| f.id == dsc).unwrap();
    assert_eq!(f.path(), Path::new("E:/Backup/Wedding").join("renamed.jpg"));
    assert!(!f.missing);
    assert_eq!(missing_count(catalog.conn()).unwrap(), 0);
}

#[test]
fn relink_leaves_a_photo_whose_new_name_is_taken() {
    let mut catalog = seeded();
    let dsc = id(catalog.conn(), "DSC_1001.jpg");
    // IMG_0401.jpg already lives in D:/Shoots/Wedding.
    let moved = relink_photos(
        catalog.conn_mut(),
        &[(dsc, PathBuf::from("D:/Shoots/Wedding/IMG_0401.jpg"))],
    )
    .unwrap();
    assert_eq!(moved, 0);
    assert_eq!(missing_count(catalog.conn()).unwrap(), 1);
}

#[test]
fn photo_sources_say_where_each_original_is() {
    let catalog = seeded();
    let (a, b, dsc) = (
        id(catalog.conn(), "IMG_0401.jpg"),
        id(catalog.conn(), "IMG_0402.jpg"),
        id(catalog.conn(), "DSC_1001.jpg"),
    );
    let found = photo_sources(catalog.conn(), &[b, 9999, a, dsc]).unwrap();
    assert_eq!(
        found.iter().map(|p| p.id).collect::<Vec<_>>(),
        vec![b, a, dsc],
        "unknown ids are left out"
    );
    assert_eq!((found[0].orientation, found[1].orientation), (6, 1));
    assert_eq!((found[1].width, found[1].height), (6000, 4000));
    assert!(found[2].missing && !found[1].missing);
    assert_eq!(
        found[2].path,
        Path::new("D:/Shoots/Wedding").join("DSC_1001.jpg")
    );
    let folders = library_folders(catalog.conn()).unwrap();
    assert!(folders.contains(&PathBuf::from("D:/Shoots/Wedding")));
}
