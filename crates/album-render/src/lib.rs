//! Draws album spreads with native Skia, following the renderer specification in
//! `docs/steps/step-05-editor.md`. `packages/renderer` does the same with CanvasKit in the
//! editor; the parity goldens in `fixtures/render/` hold both to it. `sheet` draws contact
//! sheets of spreads or photos for Claude Code, `print_sheet` the ones people print (PDF).

mod adjust;
mod alone;
mod background;
mod brush;
mod carousel;
mod color;
mod elements;
mod foil;
mod mask;
mod ornament;
mod photo;
mod placement;
mod print_sheet;
mod proof_page;
mod shaders;
mod sheet;
mod sheet_tags;
pub mod ssim;
mod text;

use album_doc::Album;
use skia_safe::{Color, Data, surfaces};

pub use skia_safe::{Canvas, Image, Rect};

pub use alone::render_frame_alone;
pub use background::gradient_points;
pub use brush::{brush_source, brush_uniforms, brush_width};
pub use carousel::{SLIDE, cover_slide, spread_slides};
pub use foil::{foil_source, foil_uniforms};
pub use mask::{RAMP, outline_path, ramp_stops};
pub use ornament::{Cmd, ornament_path, parse as parse_ornament, placements};
pub use placement::{Placement, photo_placement};
pub use print_sheet::{
    Cell, PageLayout, PageText, Paper, draw_page, page_layout, picture, picture_width, write_pdf,
};
pub use proof_page::{PROOF_WORD, render_proof_page, render_trimmed, watermark};
pub use shaders::source as texture_source;
pub use sheet::{
    MAX_SIDE, MIN_WIDTH, SheetLayout, encode_jpeg, photo_layout, photo_sheet, spread_layout,
    spread_sheet,
};
pub use sheet_tags::{SheetTag, Tags, spread_tags};
pub use text::{Fonts, MM_PER_PT, TextMetrics, UNITS_PER_MM, font_opens};

#[derive(Debug, thiserror::Error)]
pub enum RenderError {
    #[error("the album has no spread {0}")]
    NoSpread(usize),
    #[error("could not make a {0} × {1} px surface")]
    Surface(i32, i32),
    #[error("shader: {0}")]
    Shader(String),
    #[error("font: {0}")]
    Font(String),
}

/// A photo already resampled for one output (export): drawn as it is, not through its crop.
#[derive(Clone)]
pub struct Placed {
    pub image: Image,
    /// Where it goes, in millimetres from the top-left of its frame (or of the bleed box, for a
    /// background), before the frame's rotation.
    pub dst: Rect,
    /// It lands 1:1 on whole device pixels, so it is drawn with nearest sampling and not
    /// resampled again. Otherwise (rotated frames) a cubic resampler draws it.
    pub exact: bool,
}

/// Decoded photos by catalog id. Missing photos are left out of the picture.
pub trait Images {
    fn image(&self, photo: u32) -> Option<Image>;

    /// A ready layer for the photo frame with element id `frame`; it wins over `image`.
    fn placed(&self, _frame: u32) -> Option<Placed> {
        None
    }

    /// A ready layer for the spread's photo background.
    fn placed_background(&self) -> Option<Placed> {
        None
    }

    /// The LUT of the look `id`: the built-in looks unless told otherwise.
    fn look(&self, id: &str) -> Option<std::sync::Arc<album_doc::Lut>> {
        album_doc::builtin_lut(id)
    }
}

/// `images`, with looks from `looks` (a project's own as well as the built-ins).
pub struct WithLooks<'a> {
    pub images: &'a dyn Images,
    pub looks: &'a album_doc::Looks,
}

impl Images for WithLooks<'_> {
    fn image(&self, photo: u32) -> Option<Image> {
        self.images.image(photo)
    }

    fn placed(&self, frame: u32) -> Option<Placed> {
        self.images.placed(frame)
    }

    fn placed_background(&self) -> Option<Placed> {
        self.images.placed_background()
    }

    fn look(&self, id: &str) -> Option<std::sync::Arc<album_doc::Lut>> {
        self.looks.get(id)
    }
}

/// No photos at all.
pub struct NoImages;

impl Images for NoImages {
    fn image(&self, _: u32) -> Option<Image> {
        None
    }
}

/// The size in pixels of a spread with bleed at `px_per_mm`.
pub fn spread_pixels(album: &Album, px_per_mm: f32) -> (i32, i32) {
    let s = album.preset.spread_with_bleed();
    (
        (s.w as f32 * px_per_mm).round() as i32,
        (s.h as f32 * px_per_mm).round() as i32,
    )
}

/// Draws spread `index` onto `canvas`: millimetres scaled by `px_per_mm`, the bleed box's
/// top-left at the canvas origin.
pub fn draw_spread(
    canvas: &Canvas,
    album: &Album,
    index: usize,
    px_per_mm: f32,
    images: &dyn Images,
    fonts: &Fonts,
) -> Result<(), RenderError> {
    let spread = album
        .spreads
        .get(index)
        .ok_or(RenderError::NoSpread(index))?;
    let trim = album.preset.spread();
    let bleed = album.preset.bleed_mm as f32;
    canvas.save();
    canvas.scale((px_per_mm, px_per_mm));
    canvas.translate((bleed, bleed));
    let area = Rect::from_ltrb(-bleed, -bleed, trim.w as f32 + bleed, trim.h as f32 + bleed);
    let drawn = background::draw(canvas, &spread.background, area, images);
    if drawn.is_ok() {
        for element in &spread.elements {
            elements::draw(canvas, element, images, fonts);
        }
    }
    canvas.restore();
    drawn
}

/// Renders spread `index` with its bleed into a new image (8-bit, CPU).
pub fn render_spread(
    album: &Album,
    index: usize,
    px_per_mm: f32,
    images: &dyn Images,
    fonts: &Fonts,
) -> Result<Image, RenderError> {
    let (w, h) = spread_pixels(album, px_per_mm);
    let mut surface = surfaces::raster_n32_premul((w, h)).ok_or(RenderError::Surface(w, h))?;
    surface.canvas().clear(Color::WHITE);
    draw_spread(surface.canvas(), album, index, px_per_mm, images, fonts)?;
    Ok(surface.image_snapshot())
}

/// An encoded image (JPEG, PNG, …), decoded when it is first drawn.
pub fn decode(bytes: &[u8]) -> Option<Image> {
    Image::from_encoded(Data::new_copy(bytes))
}

/// The image as PNG bytes.
pub fn encode_png(image: &Image) -> Option<Vec<u8>> {
    skia_safe::png_encoder::encode_image(None, image, &Default::default()).map(|d| d.to_vec())
}

/// An image of `width` × `height` RGBA pixels, 8 bits each, unpremultiplied (`rgba_pixels`'s
/// opposite).
pub fn image_from_rgba(width: i32, height: i32, rgba: Vec<u8>) -> Option<Image> {
    let info = skia_safe::ImageInfo::new(
        (width, height),
        skia_safe::ColorType::RGBA8888,
        skia_safe::AlphaType::Unpremul,
        None,
    );
    let row = width as usize * 4;
    skia_safe::images::raster_from_data(&info, Data::new_copy(&rgba), row)
}

/// The image's pixels as RGBA, 8 bits each, unpremultiplied (for comparisons).
pub fn rgba_pixels(image: &Image) -> Option<Vec<u8>> {
    let info = skia_safe::ImageInfo::new(
        image.dimensions(),
        skia_safe::ColorType::RGBA8888,
        skia_safe::AlphaType::Unpremul,
        None,
    );
    let row = image.width() as usize * 4;
    let mut pixels = vec![0u8; row * image.height() as usize];
    image
        .read_pixels(
            &info,
            &mut pixels,
            row,
            (0, 0),
            skia_safe::image::CachingHint::Allow,
        )
        .then_some(pixels)
}
