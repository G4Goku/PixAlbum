use std::sync::mpsc;

use super::*;
use crate::edit::Edit;
use crate::model::NewAlbum;
use crate::preset::builtin_presets;
use crate::session::AlbumSession;

const T0: f64 = 1_798_000_000_000.0;

fn session(store: &AlbumStore) -> AlbumSession {
    store
        .create(
            NewAlbum {
                name: "Reception".into(),
                event: "reception".into(),
                style: "minimal-classic".into(),
                preset: builtin_presets()[0].clone(),
                spreads: 2,
            },
            T0,
        )
        .unwrap()
}

fn grow(session: &mut AlbumSession) {
    let at = session.album().spreads.len() as u32;
    session
        .edit(&[Edit::AddSpreads { at, count: 1 }], None, T0)
        .unwrap();
}

type Seen = Arc<Mutex<Vec<(u32, bool)>>>;

fn recorder() -> (OnSaved, Seen) {
    let seen: Seen = Arc::default();
    let log = Arc::clone(&seen);
    let on_saved: OnSaved = Arc::new(move |_id: &str, revision: u32, result: &Result<()>| {
        log.lock().unwrap().push((revision, result.is_ok()));
    });
    (on_saved, seen)
}

#[test]
fn flush_waits_until_the_newest_state_is_on_disk() {
    let dir = tempfile::tempdir().unwrap();
    let store = AlbumStore::new(dir.path());
    let mut session = session(&store);
    let (on_saved, seen) = recorder();
    let saver = Saver::start(on_saved, None).unwrap();
    for _ in 0..5 {
        grow(&mut session);
        let (album, history) = session.to_save();
        saver.queue(&store, album, history);
    }
    saver.flush();
    let reopened = store.open(&session.album().id, T0).unwrap().session;
    assert_eq!(reopened.album(), session.album());
    assert_eq!(reopened.history().undo_len(), 5);
    let seen = seen.lock().unwrap();
    assert_eq!(seen.last(), Some(&(5, true)));
    assert!(
        seen.windows(2).all(|w| w[0].0 < w[1].0),
        "in order: {seen:?}"
    );
}

#[test]
fn states_queued_during_a_write_are_coalesced() {
    let dir = tempfile::tempdir().unwrap();
    let store = AlbumStore::new(dir.path());
    let mut session = session(&store);
    let (gate_tx, gate_rx) = mpsc::channel::<()>();
    let (seen_tx, seen_rx) = mpsc::channel::<u32>();
    let gate = Mutex::new(gate_rx);
    let seen_tx = Mutex::new(seen_tx);
    let saver = Saver::start(
        Arc::new(move |_id: &str, revision: u32, _r: &Result<()>| {
            seen_tx.lock().unwrap().send(revision).unwrap();
            if revision == 1 {
                gate.lock().unwrap().recv().unwrap();
            }
        }),
        None,
    )
    .unwrap();
    grow(&mut session);
    let (album, history) = session.to_save();
    saver.queue(&store, album, history);
    assert_eq!(
        seen_rx.recv().unwrap(),
        1,
        "the worker is now held in the first write"
    );
    for _ in 0..10 {
        grow(&mut session);
        let (album, history) = session.to_save();
        saver.queue(&store, album, history);
    }
    gate_tx.send(()).unwrap();
    saver.flush();
    let written: Vec<u32> = seen_rx.try_iter().collect();
    assert_eq!(written, [11], "only the newest of the ten queued states");
}

#[test]
fn dropping_the_saver_writes_what_is_queued() {
    let dir = tempfile::tempdir().unwrap();
    let store = AlbumStore::new(dir.path());
    let mut session = session(&store);
    let (on_saved, _seen) = recorder();
    let saver = Saver::start(on_saved, None).unwrap();
    grow(&mut session);
    let (album, history) = session.to_save();
    saver.queue(&store, album, history);
    drop(saver);
    let reopened = store.open(&session.album().id, T0).unwrap().session;
    assert_eq!(reopened.album().revision, 1);
}

#[test]
fn a_failed_write_is_reported_and_saving_goes_on() {
    let dir = tempfile::tempdir().unwrap();
    let store = AlbumStore::new(dir.path());
    let mut session = session(&store);
    let blocked = dir.path().join("not-a-folder");
    std::fs::write(&blocked, b"x").unwrap();
    let (on_saved, seen) = recorder();
    let saver = Saver::start(on_saved, None).unwrap();
    grow(&mut session);
    let (album, history) = session.to_save();
    saver.queue(&AlbumStore::new(&blocked), album.clone(), history.clone());
    saver.flush();
    saver.queue(&store, album, history);
    saver.flush();
    assert_eq!(*seen.lock().unwrap(), [(1, false), (1, true)]);
}

#[test]
fn now_is_after_2025() {
    assert!(now_ms() > 1_735_689_600_000.0);
}
