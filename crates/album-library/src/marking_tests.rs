use album_catalog::{NewPhoto, PhotoWriter};

use super::*;

/// A catalog with `n` photos, all unmarked. Returns their ids.
fn catalog(n: usize) -> (Catalog, Vec<i64>) {
    let mut catalog = Catalog::open_in_memory().unwrap();
    let tx = catalog.begin_write().unwrap();
    let mut writer = PhotoWriter::default();
    let ids = (0..n)
        .map(|i| {
            let photo = NewPhoto {
                folder: "D:/Shoot".into(),
                name: format!("IMG_{i}.jpg"),
                fp: format!("fp{i}"),
                format: "jpeg".into(),
                ..NewPhoto::default()
            };
            writer.insert(&tx, &photo).unwrap().unwrap()
        })
        .collect();
    tx.commit().unwrap();
    (catalog, ids)
}

fn rating(catalog: &Catalog, id: i64) -> u8 {
    read_marks(catalog.conn(), &[id]).unwrap()[0].1.rating
}

fn rate(n: u8) -> MarkSet {
    MarkSet {
        rating: Some(n),
        ..MarkSet::default()
    }
}

#[test]
fn marks_undoes_and_redoes() {
    let (mut catalog, ids) = catalog(3);
    let mut history = MarkHistory::default();
    let done = history.mark(&mut catalog, &ids[..2], &rate(4)).unwrap();
    assert_eq!(done.message, "Rated 2 photos 4 stars");
    assert_eq!(done.photos.len(), 2);
    assert_eq!(history.undo_label(), Some("Rated 2 photos 4 stars"));

    let pick = MarkSet {
        flag: Some(1),
        ..MarkSet::default()
    };
    history.mark(&mut catalog, &[ids[0]], &pick).unwrap();

    let undone = history.undo(&mut catalog).unwrap();
    assert_eq!(undone.message, "Undone: Picked 1 photo");
    assert_eq!(undone.photos[0].1.flag, 0);
    let undone = history.undo(&mut catalog).unwrap();
    assert_eq!(undone.photos.len(), 2);
    assert_eq!(rating(&catalog, ids[0]), 0);
    assert_eq!(
        history.undo(&mut catalog).unwrap().message,
        "Nothing to undo"
    );

    assert_eq!(history.redo_label(), Some("Rated 2 photos 4 stars"));
    let redone = history.redo(&mut catalog).unwrap();
    assert_eq!(redone.message, "Redone: Rated 2 photos 4 stars");
    assert_eq!(rating(&catalog, ids[1]), 4);

    // A new change drops what could be redone.
    history.mark(&mut catalog, &[ids[2]], &rate(1)).unwrap();
    assert_eq!(history.redo_label(), None);
    assert_eq!(
        history.redo(&mut catalog).unwrap().message,
        "Nothing to redo"
    );
}

#[test]
fn undo_puts_back_each_photo_s_own_marks() {
    let (mut catalog, ids) = catalog(2);
    let mut history = MarkHistory::default();
    history.mark(&mut catalog, &[ids[0]], &rate(2)).unwrap();
    history.mark(&mut catalog, &ids, &rate(5)).unwrap();
    history.undo(&mut catalog).unwrap();
    assert_eq!((rating(&catalog, ids[0]), rating(&catalog, ids[1])), (2, 0));
}

#[test]
fn skips_unchanged_photos_unknown_ids_and_duplicates() {
    let (mut catalog, ids) = catalog(2);
    let mut history = MarkHistory::default();
    history.mark(&mut catalog, &[ids[0]], &rate(3)).unwrap();
    let done = history
        .mark(&mut catalog, &[ids[0], ids[1], ids[1], 9999], &rate(3))
        .unwrap();
    assert_eq!(done.message, "Rated 2 photos 3 stars");
    assert_eq!(done.photos.len(), 1, "only the photo that changed");

    let again = history.mark(&mut catalog, &ids, &rate(3)).unwrap();
    assert!(again.photos.is_empty());
    history.undo(&mut catalog).unwrap();
    assert_eq!(rating(&catalog, ids[1]), 0, "the no-op was not recorded");
}

#[test]
fn keeps_the_last_hundred_changes_and_refuses_bad_ones() {
    let (mut catalog, ids) = catalog(1);
    let mut history = MarkHistory::default();
    for i in 0..(UNDO_LIMIT + 5) {
        history
            .mark(&mut catalog, &ids, &rate((i % 5) as u8 + 1))
            .unwrap();
    }
    let mut undone = 0;
    while history.undo(&mut catalog).unwrap().message != "Nothing to undo" {
        undone += 1;
    }
    assert_eq!(undone, UNDO_LIMIT);
    assert!(history.mark(&mut catalog, &ids, &rate(9)).is_err());
    history.clear();
    assert_eq!(history.redo_label(), None);
}
