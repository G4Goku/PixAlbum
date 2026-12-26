//! The ornament scene: spread 19 (every ornament, the three foils and flat colours, a stroke, a
//! shadow, multiply, opacity, quarter turns, and foil on a rectangle, an ellipse and a line).

use album_doc::{Blend, Element, Foil, Rect, Shape, ShapeKind, Texture};

use super::{Builder, rect, shadow, stroke, texture};

impl Builder {
    fn ornament(&mut self, r: Rect, id: &str, fill: &str, foil: Option<Foil>) -> Shape {
        let mut s = Shape::ornament(self.album.take_id(), r, id, fill);
        s.foil = foil;
        s
    }
}

pub(super) fn ornaments(b: &mut Builder, index: usize) {
    let (gold, rose, silver) = (Some(Foil::Gold), Some(Foil::RoseGold), Some(Foil::Silver));
    // Left page: the mandalas and corners.
    let lotus = b.ornament(rect(5.0, 5.0, 24.0, 24.0), "lotus-mandala", "#C9A24A", gold);
    let mut sun = b.ornament(rect(31.0, 5.0, 24.0, 24.0), "sun-mandala", "#C98B78", rose);
    sun.shadow = shadow(1.0);
    let star = b.ornament(
        rect(57.0, 7.0, 20.0, 20.0),
        "star-rangoli",
        "#B8BEC2",
        silver,
    );
    let mut paisley = b.ornament(rect(5.0, 32.0, 22.0, 22.0), "paisley-ring", "#9C2F2F", None);
    paisley.stroke = stroke(0.15, "#151417");
    let mut vine = b.ornament(rect(29.0, 32.0, 22.0, 22.0), "vine-corner", "#C9A24A", gold);
    vine.rotation = 90.0;
    let mut fern = b.ornament(rect(53.0, 32.0, 22.0, 22.0), "fern-corner", "#2F6F73", None);
    fern.blend = Blend::Multiply;

    // Right page: dividers, the wreath, the film strips, foil on plain shapes.
    let scroll = b.ornament(
        rect(84.0, 4.0, 72.0, 11.0),
        "scroll-divider",
        "#C9A24A",
        gold,
    );
    let mut leaf = b.ornament(rect(84.0, 16.0, 72.0, 8.0), "leaf-divider", "#151417", None);
    leaf.opacity = 0.7;
    let wreath = b.ornament(
        rect(84.0, 27.0, 27.0, 27.0),
        "leaf-wreath",
        "#B8BEC2",
        silver,
    );
    let film = b.ornament(rect(114.0, 27.0, 42.0, 11.0), "film-35mm", "#151417", None);
    let rule = b.ornament(rect(114.0, 40.0, 42.0, 3.5), "frame-rule", "#C98B78", rose);
    let mut sprocket = b.ornament(
        rect(110.0, 49.5, 14.0, 3.0),
        "sprocket-edge",
        "#151417",
        None,
    );
    sprocket.rotation = 90.0;
    let mut card = b.shape(rect(127.0, 46.0, 14.0, 9.0), ShapeKind::Rectangle);
    card.fill = Some("#C9A24A".into());
    card.radius_mm = 1.5;
    card.foil = gold;
    let mut disc = b.shape(rect(143.0, 46.0, 13.0, 9.0), ShapeKind::Ellipse);
    disc.fill = Some("#B8BEC2".into());
    disc.foil = silver;
    let mut line = b.shape(rect(84.0, 57.0, 27.0, 0.0), ShapeKind::Line);
    line.stroke = stroke(0.8, "#C9A24A");
    line.foil = gold;

    let elements = [
        lotus, sun, star, paisley, vine, fern, scroll, leaf, wreath, film, rule, sprocket, card,
        disc, line,
    ]
    .into_iter()
    .map(Element::Shape)
    .collect();
    b.set(index, texture(Texture::Paper), elements);
}
