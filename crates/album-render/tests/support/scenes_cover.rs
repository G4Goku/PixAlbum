//! The cover scene: the parity album's photo-wrap cover, drawn from its cover view (trim = the
//! visible cover, bleed = the wrap). A photo across the whole sheet, a framed photo on the back,
//! the title turned on the spine, the title and a gold mandala on the front.

use album_doc::{
    Background, CoverSpec, Crop, Edit, Element, Foil, PhotoFrame, Shape, TextAlign, TextBox, apply,
};

use super::{Builder, photo, rect, stroke};

pub(super) fn cover(b: &mut Builder) {
    // Set by hand, so that more scenes do not move the cover's golden.
    let spec = CoverSpec {
        paper: "photo".into(),
        spine_mm: Some(10.5),
        wrap_mm: 6.0,
        joint_mm: 4.0,
        overhang_mm: 2.0,
        boards_mm: 3.0,
    };
    let box_ = spec.layout(b.album.preset.page, b.album.spreads.len());
    let light = "#F7F1EB";

    let mut back = PhotoFrame::new(0, rect(14.0, 12.0, 52.0, 38.0));
    back.photo = photo(2);
    back.crop = Crop {
        cx: 0.5,
        cy: 0.4,
        zoom: 1.0,
    };
    back.border = stroke(0.8, light);

    let (cx, cy) = (box_.spine_x() + box_.spine / 2.0, box_.h / 2.0);
    let mut spine = TextBox::new(
        0,
        rect(cx - 22.0, cy - 3.0, 44.0, 6.0),
        "Parity",
        "Lora",
        12.0,
    );
    spine.rotation = 90.0;
    spine.align = TextAlign::Center;
    spine.color = light.into();

    let front_x = box_.front_x();
    let mut title = TextBox::new(
        0,
        rect(front_x + 8.0, 14.0, box_.board - 16.0, 10.0),
        "Parity album",
        "Playfair Display",
        20.0,
    );
    title.align = TextAlign::Center;
    title.color = light.into();
    let mut mandala = Shape::ornament(
        0,
        rect(front_x + box_.board / 2.0 - 11.0, 30.0, 22.0, 22.0),
        "lotus-mandala",
        "#C9A24A",
    );
    mandala.foil = Some(Foil::Gold);

    let edit = Edit::AddCover {
        spec,
        background: Background::Image {
            photo: photo(1).unwrap(),
            crop: Crop::default(),
            opacity: 0.8,
            color: "#151417".into(),
        },
        elements: vec![
            Element::Photo(back),
            Element::Text(spine),
            Element::Text(title),
            Element::Shape(mandala),
        ],
    };
    apply(&mut b.album, &edit).unwrap();
}
