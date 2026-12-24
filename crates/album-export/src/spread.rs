//! The photo layers of one spread, made from the originals at the output resolution, and handed
//! to `album-render` through its `Images` hook.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use album_doc::{Album, Background, Crop, Element, Rect};
use album_render::{Images, Placed};
use skia_safe::{AlphaType, ColorType, Data, Image, ImageInfo, images};

use crate::Error;
use crate::compose::Working;
use crate::layer::{Device, effective_ppi, plan};
use crate::profiles::{Conversion, Intent, Pixels};
use crate::resample::{Layer, make_layer};
use crate::source::{Depth, Sources, decode, upright_size};

/// A photo profile and depth, and its conversion (`None`: already in the working space).
type Made = HashMap<(Vec<u8>, Depth), Option<Arc<Conversion>>>;

/// Colour conversions from photo profiles to the working space, made once per profile.
#[derive(Default)]
pub struct Conversions {
    made: Mutex<Made>,
}

impl Conversions {
    /// The conversion for photos tagged `icc` (or untagged), or `None` when they are already
    /// in the working space.
    fn get(
        &self,
        icc: &[u8],
        profile: &crate::ColorProfile,
        working: &Working,
        depth: Depth,
    ) -> Result<Option<Arc<Conversion>>, Error> {
        let key = (icc.to_vec(), depth);
        if let Some(c) = self.made.lock().expect("conversion cache").get(&key) {
            return Ok(c.clone());
        }
        let made = if profile.same_as(&working.profile) {
            None
        } else {
            let px = match depth {
                Depth::Eight => Pixels::Rgba8,
                Depth::Sixteen => Pixels::Rgba16,
            };
            Some(Arc::new(Conversion::new(
                profile,
                px,
                &working.profile,
                px,
                Intent::Relative,
            )?))
        };
        self.made
            .lock()
            .expect("conversion cache")
            .insert(key, made.clone());
        Ok(made)
    }
}

/// One photo on the spread, for the report.
#[derive(Clone, Debug, PartialEq)]
pub struct PhotoUse {
    /// The frame's element id; `None` for the background.
    pub frame: Option<u32>,
    pub photo: u32,
    /// Upright source pixels per inch of print.
    pub ppi: f64,
}

/// The layers of one spread.
#[derive(Default)]
pub struct SpreadLayers {
    frames: HashMap<u32, Placed>,
    background: Option<Placed>,
    pub uses: Vec<PhotoUse>,
    /// Bytes of pixels held.
    pub bytes: usize,
}

impl Images for SpreadLayers {
    fn image(&self, _: u32) -> Option<Image> {
        None
    }

    fn placed(&self, frame: u32) -> Option<Placed> {
        self.frames.get(&frame).cloned()
    }

    fn placed_background(&self) -> Option<Placed> {
        self.background.clone()
    }
}

/// Where a photo shows on the spread.
struct Spot {
    frame: Option<u32>,
    area: Rect,
    rotation: f64,
    crop: Crop,
}

/// Makes every photo layer of spread `index`. Each original is decoded once, even when it is
/// used twice, and dropped as soon as its layers are made.
pub fn spread_layers(
    album: &Album,
    index: usize,
    device: &Device,
    sources: &dyn Sources,
    working: &Working,
    depth: Depth,
    conversions: &Conversions,
) -> Result<SpreadLayers, Error> {
    let spread = album.spreads.get(index).ok_or(Error::NoSpread(index))?;
    let mut spots: Vec<(u32, Spot)> = Vec::new();
    if let Background::Image { photo, crop, .. } = &spread.background {
        let bleed = album.preset.bleed_mm;
        let trim = album.preset.spread();
        let area = Rect {
            x: -bleed,
            y: -bleed,
            w: trim.w + 2.0 * bleed,
            h: trim.h + 2.0 * bleed,
        };
        spots.push((
            photo.id,
            Spot {
                frame: None,
                area,
                rotation: 0.0,
                crop: *crop,
            },
        ));
    }
    for e in &spread.elements {
        if let Element::Photo(f) = e
            && let (Some(photo), false) = (&f.photo, f.hidden)
        {
            spots.push((
                photo.id,
                Spot {
                    frame: Some(f.id),
                    area: f.rect,
                    rotation: f.rotation,
                    crop: f.crop,
                },
            ));
        }
    }
    spots.sort_by_key(|(photo, _)| *photo);

    let mut out = SpreadLayers::default();
    let mut i = 0;
    while i < spots.len() {
        let photo = spots[i].0;
        let end = i + spots[i..].iter().take_while(|(p, _)| *p == photo).count();
        let source = sources.source(photo).ok_or(Error::Missing(photo))?;
        let original =
            decode(&source.path, depth).map_err(|e| Error::Unreadable(photo, e.to_string()))?;
        let upright = upright_size(original.width, original.height, source.orientation);
        let icc = original.icc.clone().unwrap_or_default();
        let to_working = conversions.get(&icc, &original.profile(), working, depth)?;
        for (_, spot) in &spots[i..end] {
            out.uses.push(PhotoUse {
                frame: spot.frame,
                photo,
                ppi: effective_ppi(spot.area, spot.crop, upright),
            });
            let Some(p) = plan(device, spot.area, spot.rotation, spot.crop, upright) else {
                continue;
            };
            let layer = make_layer(&original, source.orientation, &p, to_working.as_deref())?;
            out.bytes += layer.pixels.bytes().len();
            let placed = Placed {
                image: skia_image(&layer, working)?,
                dst: skia_safe::Rect::from_xywh(
                    p.dst.x as f32,
                    p.dst.y as f32,
                    p.dst.w as f32,
                    p.dst.h as f32,
                ),
                exact: p.exact,
            };
            match spot.frame {
                Some(id) => {
                    out.frames.insert(id, placed);
                }
                None => out.background = Some(placed),
            }
        }
        i = end;
    }
    Ok(out)
}

/// The layer as a Skia image tagged with the working space, so Skia draws it unconverted.
fn skia_image(layer: &Layer, working: &Working) -> Result<Image, Error> {
    let (kind, bytes_per_px) = match layer.pixels.depth() {
        Depth::Eight => (ColorType::RGBA8888, 4),
        Depth::Sixteen => (ColorType::R16G16B16A16UNorm, 8),
    };
    let info = ImageInfo::new(
        (layer.width as i32, layer.height as i32),
        kind,
        AlphaType::Opaque,
        Some(working.space.clone()),
    );
    images::raster_from_data(
        &info,
        Data::new_copy(layer.pixels.bytes()),
        layer.width as usize * bytes_per_px,
    )
    .ok_or_else(|| {
        Error::Render(format!(
            "could not make a {} × {} layer",
            layer.width, layer.height
        ))
    })
}
