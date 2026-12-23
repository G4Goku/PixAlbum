use std::sync::Mutex;
use std::time::{Duration, Instant};

use album_imaging::parse_xmp;

use super::*;

fn marks(rating: u8, flag: i8, label: Option<&str>) -> Marks {
    Marks {
        rating,
        flag,
        label: label.map(str::to_string),
    }
}

#[test]
fn creates_and_updates_sidecars_without_touching_the_photo() {
    let dir = tempfile::tempdir().unwrap();
    let photo = dir.path().join("IMG_1.JPG");
    fs::write(&photo, b"not really a jpeg").unwrap();

    let path = write_sidecar(&photo, &marks(4, 0, Some("red"))).unwrap();
    assert_eq!(path, dir.path().join("IMG_1.xmp"));
    let info = parse_xmp(&fs::read_to_string(&path).unwrap());
    assert_eq!((info.rating, info.label.as_deref()), (Some(4), Some("red")));

    // Rejected photos are written as -1, the label goes when cleared.
    write_sidecar(&photo, &marks(4, -1, None)).unwrap();
    let info = parse_xmp(&fs::read_to_string(&path).unwrap());
    assert_eq!((info.rating, info.label), (Some(-1), None));

    assert_eq!(fs::read(&photo).unwrap(), b"not really a jpeg");
    let names: Vec<_> = fs::read_dir(dir.path())
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    assert_eq!(names.len(), 2, "no temporary files left: {names:?}");
}

#[test]
fn uses_the_sidecar_import_read() {
    let dir = tempfile::tempdir().unwrap();
    let photo = dir.path().join("DSC_7.jpg");
    let darktable = dir.path().join("DSC_7.jpg.xmp");
    fs::write(
        &darktable,
        r#"<x:xmpmeta xmlns:x="adobe:ns:meta/"><rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"><rdf:Description rdf:about="" xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:subject><rdf:Bag><rdf:li>Family</rdf:li></rdf:Bag></dc:subject></rdf:Description></rdf:RDF></x:xmpmeta>"#,
    )
    .unwrap();
    assert_eq!(sidecar_path(&photo), darktable);
    write_sidecar(&photo, &marks(2, 1, Some("green"))).unwrap();
    let info = parse_xmp(&fs::read_to_string(&darktable).unwrap());
    assert_eq!(info.rating, Some(2), "picks have no XMP property");
    assert_eq!(info.keywords, ["Family"]);
}

#[test]
fn leaves_unreadable_sidecars_alone() {
    let dir = tempfile::tempdir().unwrap();
    let photo = dir.path().join("A.jpg");
    let sidecar = dir.path().join("A.xmp");
    fs::write(&sidecar, "<broken").unwrap();
    assert!(write_sidecar(&photo, &marks(1, 0, None)).is_err());
    assert_eq!(fs::read_to_string(&sidecar).unwrap(), "<broken");
}

#[test]
fn writer_keeps_the_last_marks_and_reports_problems() {
    let dir = tempfile::tempdir().unwrap();
    let photo = dir.path().join("B.jpg");
    let problems: Arc<Mutex<Vec<(usize, String)>>> = Arc::default();
    let sink = problems.clone();
    let writer = SidecarWriter::start(Arc::new(move |n, why: &str| {
        sink.lock().unwrap().push((n, why.to_string()));
    }))
    .unwrap();
    writer.write(vec![
        (photo.clone(), marks(1, 0, None)),
        (photo.clone(), marks(5, 0, Some("blue"))),
    ]);
    writer.write(vec![(
        dir.path().join("missing").join("C.jpg"),
        marks(3, 0, None),
    )]);

    let deadline = Instant::now() + Duration::from_secs(5);
    while problems.lock().unwrap().is_empty() && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(10));
    }
    let info = parse_xmp(&fs::read_to_string(dir.path().join("B.xmp")).unwrap());
    assert_eq!(
        (info.rating, info.label.as_deref()),
        (Some(5), Some("blue"))
    );
    let problems = problems.lock().unwrap();
    assert_eq!(problems.len(), 1);
    assert_eq!(problems[0].0, 1);
    assert!(problems[0].1.contains("C.jpg"), "{}", problems[0].1);
}
