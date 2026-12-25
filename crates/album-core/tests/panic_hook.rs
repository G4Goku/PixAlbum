//! The crash hook, in its own process: a panic on another thread lands in `crash.log`, later
//! ones are appended, and a full file is set aside first.

use std::fs;
use std::path::PathBuf;

use album_core::crash::{CRASH_FILE, MAX_CRASH_BYTES, install_panic_hook};

fn panic_on_a_thread(message: &'static str) {
    let joined = std::thread::Builder::new()
        .name("worker-7".into())
        .spawn(move || panic!("{message}"))
        .unwrap()
        .join();
    assert!(joined.is_err());
}

#[test]
fn panics_reach_the_crash_log() {
    let dir: PathBuf = std::env::temp_dir().join(format!("pxa-crash-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    install_panic_hook(&dir, "9.9.9");
    let log = dir.join(CRASH_FILE);

    panic_on_a_thread("boom 12.1");
    let text = fs::read_to_string(&log).unwrap();
    assert!(
        text.contains("PixAlbum 9.9.9 panicked on thread \"worker-7\""),
        "{text}"
    );
    assert!(text.contains("panic_hook.rs:"), "{text}");
    assert!(text.contains("boom 12.1"), "{text}");

    panic_on_a_thread("second boom");
    let text = fs::read_to_string(&log).unwrap();
    assert!(
        text.contains("boom 12.1") && text.contains("second boom"),
        "{text}"
    );

    // A full file is renamed before the next entry.
    fs::write(&log, vec![b'x'; MAX_CRASH_BYTES as usize + 1]).unwrap();
    panic_on_a_thread("after rotation");
    assert!(dir.join("crash.old.log").exists());
    let text = fs::read_to_string(&log).unwrap();
    assert!(
        text.contains("after rotation") && !text.contains("xxxx"),
        "{text}"
    );

    let _ = fs::remove_dir_all(&dir);
}
