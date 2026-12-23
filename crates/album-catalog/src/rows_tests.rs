use super::*;
use crate::test_photos::{at, seeded};

#[test]
fn rows_carry_what_a_table_shows() {
    let catalog = seeded();
    let page = photo_rows(catalog.conn(), "", PhotoSort::Time, false, 0, 10).unwrap();
    assert_eq!(page.total, 4);
    let names: Vec<&str> = page.rows.iter().map(|r| r.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "IMG_0401.jpg",
            "IMG_0402.jpg",
            "DSC_1000.jpg",
            "DSC_1001.jpg"
        ]
    );

    let first = &page.rows[0];
    assert_eq!(first.folder, "D:/Shoots/Wedding");
    assert_eq!(first.taken_ms, Some(at(2026, 12, 20, 16, 30)));
    assert_eq!((first.rating, first.flag), (5, 1));
    assert_eq!(first.label.as_deref(), Some("red"));
    assert_eq!(first.camera.as_deref(), Some("Nikon Z 6"));
    assert_eq!((first.width, first.height), (6000, 4000));
    assert_eq!(first.keywords, ["Bride"]);
    assert!(!first.missing);

    // Turned upright: width and height swap.
    assert_eq!((page.rows[1].width, page.rows[1].height), (4000, 6000));
    let last = &page.rows[3];
    assert_eq!((last.taken_ms, last.camera.as_deref()), (None, None));
    assert!(last.missing);
}

#[test]
fn pages_through_a_filtered_list() {
    let catalog = seeded();
    let conn = catalog.conn();
    let page = photo_rows(conn, "rating>=1", PhotoSort::Name, false, 0, 2).unwrap();
    assert_eq!(page.total, 3, "the total ignores the page");
    let names: Vec<&str> = page.rows.iter().map(|r| r.name.as_str()).collect();
    assert_eq!(names, ["DSC_1001.jpg", "IMG_0401.jpg"]);

    let next = photo_rows(conn, "rating>=1", PhotoSort::Name, false, 2, 2).unwrap();
    let names: Vec<&str> = next.rows.iter().map(|r| r.name.as_str()).collect();
    assert_eq!(names, ["IMG_0402.jpg"]);

    let past = photo_rows(conn, "rating>=1", PhotoSort::Name, false, 9, 2).unwrap();
    assert!(past.rows.is_empty());
    assert_eq!(past.total, 3);

    assert!(photo_rows(conn, "rating>>3", PhotoSort::Time, false, 0, 5).is_err());
}

#[test]
fn counts_the_library() {
    let catalog = seeded();
    let counts = library_counts(catalog.conn()).unwrap();
    assert_eq!(
        counts,
        LibraryCounts {
            photos: 4,
            picks: 1,
            rejects: 1,
            rated: 3,
            labelled: 2,
            missing: 1,
            without_preview: 4,
        }
    );
}

#[test]
fn counts_an_empty_library() {
    let catalog = crate::Catalog::open_in_memory().unwrap();
    assert_eq!(
        library_counts(catalog.conn()).unwrap(),
        LibraryCounts::default()
    );
}
