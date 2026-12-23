use super::*;
use crate::test_photos::seeded;

fn id(conn: &Connection, name: &str) -> u32 {
    conn.query_row("SELECT id FROM photos WHERE name = ?1", [name], |r| {
        r.get(0)
    })
    .unwrap()
}

#[test]
fn matches_names_with_any_separator_folder_or_extension() {
    let catalog = seeded();
    let conn = catalog.conn();
    let text = "img_0402.JPG, \"DSC_1000\"\nD:\\Client\\IMG_0401.CR3; IMG_9999.jpg OR DSC_1000.jpg";
    let m = match_names(conn, text).unwrap();
    assert_eq!(
        m.ids,
        [
            id(conn, "IMG_0402.jpg"),
            id(conn, "DSC_1000.jpg"),
            id(conn, "IMG_0401.jpg")
        ]
    );
    // DSC_1000 twice counts once.
    assert_eq!((m.asked, m.found), (4, 3));
    assert_eq!(m.not_found, ["IMG_9999.jpg"]);
    assert!(m.repeated.is_empty());
}

#[test]
fn numbers_alone_match_names_ending_in_them() {
    let catalog = seeded();
    let conn = catalog.conn();
    let m = match_names(conn, "0401 1001 01").unwrap();
    assert_eq!(m.ids, [id(conn, "IMG_0401.jpg"), id(conn, "DSC_1001.jpg")]);
    // Two digits are too few to guess from.
    assert_eq!(m.not_found, ["01"]);
}

#[test]
fn reports_names_that_several_photos_share() {
    let catalog = seeded();
    let conn = catalog.conn();
    conn.execute(
        "INSERT INTO folders (path) VALUES ('E:/Second shooter')",
        [],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO photos (folder_id, name, size, mtime_ms, fp, format, imported_ms) \
         VALUES ((SELECT id FROM folders WHERE path = 'E:/Second shooter'), 'IMG_0401.JPG', 1, 1, \
                 'b1', 'jpeg', 1)",
        [],
    )
    .unwrap();
    let m = match_names(conn, "IMG_0401").unwrap();
    assert_eq!(m.ids.len(), 2);
    assert_eq!((m.asked, m.found), (1, 1));
    assert_eq!(m.repeated, ["IMG_0401"]);
}

#[test]
fn keeps_a_name_with_spaces_whole_when_it_matches() {
    let catalog = seeded();
    let conn = catalog.conn();
    conn.execute(
        "UPDATE photos SET name = 'First dance 1.jpg' WHERE name = 'DSC_1001.jpg'",
        [],
    )
    .unwrap();
    let m = match_names(conn, "First dance 1.jpg\nnothing here").unwrap();
    assert_eq!(m.ids, [id(conn, "First dance 1.jpg")]);
    assert_eq!(m.not_found, ["nothing", "here"]);
}

#[test]
fn adds_keywords_once() {
    let mut catalog = seeded();
    let a = i64::from(id(catalog.conn(), "IMG_0401.jpg"));
    let b = i64::from(id(catalog.conn(), "IMG_0402.jpg"));
    let conn = catalog.conn_mut();
    assert_eq!(add_keyword(conn, &[a, b, 9999], "Client picks").unwrap(), 2);
    assert_eq!(add_keyword(conn, &[a], "client PICKS").unwrap(), 0);
    // IMG_0401 already has "Bride" from import.
    assert_eq!(add_keyword(conn, &[a], "bride").unwrap(), 0);
    assert!(add_keyword(conn, &[a], "  ").is_err());
}
