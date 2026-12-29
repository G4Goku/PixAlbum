use std::fs;

use super::*;
use crate::edit::Edit;
use crate::history::HISTORY_LIMIT;
use crate::preset::builtin_presets;
use crate::testing::content;
use crate::versions::AUTO_KEEP;

const T0: f64 = 1_798_000_000_000.0;
const DAY: f64 = 86_400_000.0;

fn spec(spreads: u32) -> NewAlbum {
    NewAlbum {
        name: "Anu & Rahul".into(),
        event: "wedding-kerala".into(),
        style: "minimal-classic".into(),
        preset: builtin_presets()[16].clone(),
        spreads,
    }
}

fn save(store: &AlbumStore, session: &mut AlbumSession) {
    let (album, history) = session.to_save();
    store.write(&album, &history).unwrap();
    session.mark_saved(album.revision);
}

fn edit(store: &AlbumStore, session: &mut AlbumSession, edit: Edit, at: f64) {
    assert!(session.edit(&[edit], None, at).unwrap().is_some());
    save(store, session);
}

fn album_file(dir: &Path, id: &str) -> PathBuf {
    dir.join("albums").join(format!("{id}.json"))
}

/// The Step 4 done criterion.
#[test]
fn create_edit_save_reopen_and_undo_a_hundred_steps() {
    let dir = tempfile::tempdir().unwrap();
    let store = AlbumStore::new(dir.path());
    let mut session = store.create(spec(10), T0).unwrap();
    let created = session.album().clone();
    for i in 0..HISTORY_LIMIT {
        let ids: Vec<u32> = session.album().spreads.iter().map(|s| s.id).collect();
        let change = match i % 4 {
            0 => Edit::AddSpreads {
                at: (i % 5) as u32,
                count: 1,
            },
            1 => Edit::MoveSpreads {
                ids: vec![ids[0]],
                to: ids.len() as u32,
            },
            2 => Edit::Rename {
                name: format!("Album {i}"),
            },
            _ => Edit::DuplicateSpreads {
                ids: vec![ids[ids.len() - 1]],
            },
        };
        edit(&store, &mut session, change, T0 + i as f64);
    }
    let edited = session.album().clone();
    drop(session);

    let opened = store.open(&created.id, T0 + 1_000.0).unwrap();
    assert_eq!(opened.notice, None);
    let mut session = opened.session;
    assert_eq!(session.album(), &edited);
    assert_eq!(session.history().undo_len(), HISTORY_LIMIT);
    for _ in 0..HISTORY_LIMIT {
        session.undo(T0 + 2_000.0).unwrap().expect("a step to undo");
    }
    assert_eq!(content(session.album()), content(&created));
    for _ in 0..HISTORY_LIMIT {
        session.redo(T0 + 3_000.0).unwrap().expect("a step to redo");
    }
    assert_eq!(content(session.album()), content(&edited));
}

#[test]
fn list_shows_albums_by_last_change() {
    let dir = tempfile::tempdir().unwrap();
    let store = AlbumStore::new(dir.path());
    assert!(store.list().unwrap().is_empty());
    let mut a = store.create(spec(2), T0).unwrap();
    let b = store.create(spec(3), T0 + 5.0).unwrap();
    let order = |s: &AlbumStore| {
        s.list()
            .unwrap()
            .into_iter()
            .map(|x| x.id)
            .collect::<Vec<_>>()
    };
    assert_eq!(order(&store), [b.album().id.clone(), a.album().id.clone()]);
    edit(
        &store,
        &mut a,
        Edit::Rename {
            name: "Haldi".into(),
        },
        T0 + 10.0,
    );
    assert_eq!(order(&store)[0], a.album().id);
    let first = &store.list().unwrap()[0];
    assert_eq!((first.name.as_str(), first.spreads), ("Haldi", 2));
    assert_eq!(first.problem, None);
}

#[test]
fn a_copy_is_added_as_its_own_album() {
    let dir = tempfile::tempdir().unwrap();
    let store = AlbumStore::new(dir.path());
    let a = store.create(spec(2), T0).unwrap();
    let mut copy = a.album().clone();
    copy.name = "  Parents' book ".into();
    copy.preset = builtin_presets()[1].clone();
    copy.revision = 7;
    let b = store.add(copy, T0 + 5.0).unwrap();
    let added = b.album();
    assert_ne!(added.id, a.album().id);
    assert_eq!((added.name.as_str(), added.revision), ("Parents' book", 0));
    assert_eq!((added.created_ms, added.modified_ms), (T0 + 5.0, T0 + 5.0));
    assert_eq!(store.read_saved(&added.id).unwrap(), *added);
    assert_eq!(store.list().unwrap().len(), 2);
    assert_eq!(
        store.read_saved(&a.album().id).unwrap(),
        *a.album(),
        "the original stays"
    );

    let mut nameless = a.album().clone();
    nameless.name = " ".into();
    assert!(store.add(nameless, T0).is_err());
    let mut broken = a.album().clone();
    broken.next_id = 1;
    assert!(store.add(broken, T0).is_err(), "a damaged album is refused");
    assert_eq!(store.list().unwrap().len(), 2);
}

#[test]
fn a_history_for_another_album_state_is_dropped() {
    let dir = tempfile::tempdir().unwrap();
    let store = AlbumStore::new(dir.path());
    let mut session = store.create(spec(2), T0).unwrap();
    edit(
        &store,
        &mut session,
        Edit::AddSpreads { at: 0, count: 1 },
        T0,
    );
    let file = album_file(dir.path(), &session.album().id);
    let text = fs::read_to_string(&file)
        .unwrap()
        .replace("\"revision\": 1", "\"revision\": 7");
    fs::write(&file, text).unwrap();
    let opened = store.open(&session.album().id, T0).unwrap();
    assert_eq!(opened.session.undo_label(), None);
    assert_eq!(
        opened.session.album().spreads.len(),
        3,
        "the album itself is fine"
    );
}

#[test]
fn leftover_temp_files_are_ignored_then_cleaned() {
    let dir = tempfile::tempdir().unwrap();
    let store = AlbumStore::new(dir.path());
    let session = store.create(spec(2), T0).unwrap();
    let id = session.album().id.clone();
    let stray = dir
        .path()
        .join("albums")
        .join(format!(".{id}.json.991.0.tmp"));
    fs::write(&stray, b"{ half a fi").unwrap();
    assert_eq!(store.list().unwrap().len(), 1);
    store.open(&id, T0).unwrap();
    assert!(!stray.exists());
}

#[test]
fn a_damaged_album_opens_from_its_latest_version() {
    let dir = tempfile::tempdir().unwrap();
    let store = AlbumStore::new(dir.path());
    let mut session = store.create(spec(4), T0).unwrap();
    let id = session.album().id.clone();
    let saved = store
        .save_version(session.album(), "Before review", false, T0)
        .unwrap();
    let kept = session.album().clone();
    let read = store.version_album(&id, &saved.file).unwrap();
    assert_eq!(content(&read), content(&kept), "a version reads back");
    assert!(store.version_album(&id, "../album.json").is_err());
    edit(
        &store,
        &mut session,
        Edit::RemoveSpreads { ids: vec![2] },
        T0 + 1.0,
    );
    fs::write(album_file(dir.path(), &id), b"{\"schema\": 1, \"na").unwrap();

    assert!(store.list().unwrap()[0].problem.is_some());
    let opened = store.open(&id, T0 + 2.0).unwrap();
    let notice = opened.notice.expect("a notice");
    assert!(notice.contains("Before review"), "{notice}");
    assert_eq!(content(opened.session.album()), content(&kept));
    let names: Vec<String> = fs::read_dir(dir.path().join("albums"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert!(names.iter().any(|n| n.contains(".damaged-")), "{names:?}");
    let listed = store.list().unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].problem, None);
}

#[test]
fn damaged_without_versions_or_newer_files_are_errors() {
    let dir = tempfile::tempdir().unwrap();
    let store = AlbumStore::new(dir.path());
    let id = store.create(spec(2), T0).unwrap().album().id.clone();
    let file = album_file(dir.path(), &id);
    fs::write(&file, b"nope").unwrap();
    assert!(matches!(store.open(&id, T0), Err(DocError::Damaged(_))));

    let newer = br#"{"schema": 99}"#;
    fs::write(&file, newer).unwrap();
    assert!(matches!(store.open(&id, T0), Err(DocError::TooNew { .. })));
    assert_eq!(fs::read(&file).unwrap(), newer, "left as it was");
}

#[test]
fn one_automatic_version_a_day_and_only_after_changes() {
    let dir = tempfile::tempdir().unwrap();
    let store = AlbumStore::new(dir.path());
    let mut session = store.create(spec(2), T0).unwrap();
    let id = session.album().id.clone();
    let count = |s: &AlbumStore| s.versions(&id).unwrap().len();
    store.open(&id, T0).unwrap();
    assert_eq!(count(&store), 1, "first open saves one");
    store.open(&id, T0 + 60_000.0).unwrap();
    assert_eq!(count(&store), 1, "not twice a day");
    edit(
        &store,
        &mut session,
        Edit::AddSpreads { at: 0, count: 1 },
        T0,
    );
    store.open(&id, T0 + 120_000.0).unwrap();
    assert_eq!(count(&store), 1, "still the same day");
    store.open(&id, T0 + DAY).unwrap();
    assert_eq!(count(&store), 2, "a new day after a change");
    store.open(&id, T0 + 2.0 * DAY).unwrap();
    assert_eq!(count(&store), 2, "nothing changed since");
    let v = &store.versions(&id).unwrap()[0];
    assert_eq!((v.label.as_str(), v.auto, v.spreads), ("Opened", true, 3));
}

#[test]
fn keeps_the_newest_automatic_versions_and_every_manual_one() {
    let dir = tempfile::tempdir().unwrap();
    let store = AlbumStore::new(dir.path());
    let session = store.create(spec(2), T0).unwrap();
    let album = session.album();
    store
        .save_version(album, "Sent to client", false, T0)
        .unwrap();
    for i in 0..AUTO_KEEP + 5 {
        store
            .save_version(album, "Opened", true, T0 + 1.0 + i as f64)
            .unwrap();
    }
    let all = store.versions(&album.id).unwrap();
    assert_eq!(all.iter().filter(|v| v.auto).count(), AUTO_KEEP);
    assert_eq!(all.last().unwrap().label, "Sent to client");
    assert!(
        all.windows(2).all(|w| w[0].created_ms >= w[1].created_ms),
        "newest first"
    );
}

#[test]
fn restoring_a_version_is_one_undoable_step() {
    let dir = tempfile::tempdir().unwrap();
    let store = AlbumStore::new(dir.path());
    let mut session = store.create(spec(3), T0).unwrap();
    let draft = session.album().clone();
    let v = store
        .save_version(&draft, "First draft", false, T0)
        .unwrap();
    edit(
        &store,
        &mut session,
        Edit::AddSpreads { at: 1, count: 2 },
        T0 + 1.0,
    );
    edit(
        &store,
        &mut session,
        Edit::Rename {
            name: "Final".into(),
        },
        T0 + 2.0,
    );
    let edited = session.album().clone();

    let label = store.restore(&mut session, &v.file, T0 + 3.0).unwrap();
    assert_eq!(label.as_deref(), Some("Restored “First draft”"));
    assert_eq!(content(session.album()), content(&draft));
    assert!(
        session.album().next_id >= edited.next_id,
        "ids never go backwards"
    );
    let labels: Vec<String> = store
        .versions(&draft.id)
        .unwrap()
        .into_iter()
        .map(|v| v.label)
        .collect();
    assert!(
        labels.contains(&"Before restoring “First draft”".to_string()),
        "{labels:?}"
    );

    session.undo(T0 + 4.0).unwrap();
    assert_eq!(content(session.album()), content(&edited));
}

#[test]
fn deleting_keeps_a_last_version() {
    let dir = tempfile::tempdir().unwrap();
    let store = AlbumStore::new(dir.path());
    let id = store.create(spec(2), T0).unwrap().album().id.clone();
    store.delete(&id, T0 + 1.0).unwrap();
    assert!(store.list().unwrap().is_empty());
    assert!(matches!(store.open(&id, T0), Err(DocError::NotFound(_))));
    let kept = store.versions(&id).unwrap();
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].label, "Before the album was deleted");
    assert!(!kept[0].auto);
}

#[test]
fn names_from_outside_are_checked() {
    let dir = tempfile::tempdir().unwrap();
    let store = AlbumStore::new(dir.path());
    let session = store.create(spec(2), T0).unwrap();
    for bad in ["../x", "A1", "", "a/b", "a\\b"] {
        assert!(
            matches!(store.open(bad, T0), Err(DocError::Invalid(_))),
            "{bad:?}"
        );
    }
    let id = &session.album().id;
    assert!(store.delete_version(id, "../../album.json").is_err());
    assert!(
        store
            .delete_version(id, "0000000000001-manual-r0.json")
            .is_err()
    );
}
