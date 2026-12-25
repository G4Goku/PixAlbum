//! Spread backgrounds: colour, gradient, photo, texture. They fill the bleed box.

use album_doc::Background;
use skia_safe::gradient::{
    Colors, Gradient, Interpolation, interpolation, shaders::linear_gradient,
};
use skia_safe::{Canvas, ClipOp, Paint, Point, Rect, TileMode};

use crate::color::color4f;
use crate::photo::{draw_photo, draw_placed};
use crate::{Images, RenderError, shaders};

pub fn draw(
    canvas: &Canvas,
    background: &Background,
    area: Rect,
    images: &dyn Images,
) -> Result<(), RenderError> {
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    match background {
        Background::Color { color } => {
            paint.set_color4f(color4f(color, 1.0), None);
        }
        Background::Gradient { from, to, angle } => {
            let colors = [color4f(from, 1.0), color4f(to, 1.0)];
            let gradient = Gradient::new(
                Colors::new_evenly_spaced(&colors, TileMode::Clamp, None),
                // In sRGB, as the editor does, whatever space the output is in.
                Interpolation {
                    color_space: interpolation::ColorSpace::SRGB,
                    ..Interpolation::default()
                },
            );
            let shader = linear_gradient(gradient_points(area, *angle), &gradient, None)
                .ok_or_else(|| RenderError::Shader("gradient".into()))?;
            paint.set_shader(shader);
        }
        Background::Image {
            photo,
            crop,
            opacity,
            color,
        } => {
            paint.set_color4f(color4f(color, 1.0), None);
            canvas.draw_rect(area, &paint);
            if let Some(placed) = images.placed_background() {
                canvas.save();
                canvas.clip_rect(area, ClipOp::Intersect, true);
                draw_placed(
                    canvas,
                    &placed,
                    (area.left, area.top),
                    None,
                    *opacity as f32,
                );
                canvas.restore();
            } else if let Some(image) = images.image(photo.id) {
                canvas.save();
                canvas.clip_rect(area, ClipOp::Intersect, true);
                draw_photo(canvas, &image, area, *crop, None, *opacity as f32);
                canvas.restore();
            }
            return Ok(());
        }
        Background::Texture {
            texture,
            color,
            ink,
            scale,
        } => {
            let shader =
                shaders::texture(*texture, color, ink, *scale).map_err(RenderError::Shader)?;
            paint.set_shader(shader);
        }
    }
    canvas.draw_rect(area, &paint);
    Ok(())
}

/// The gradient line for a CSS-style angle (degrees; 90 runs left to right, 180 top to bottom):
/// through the centre, long enough that the corners get the end colours.
pub fn gradient_points(area: Rect, angle: f64) -> (Point, Point) {
    let rad = angle.to_radians();
    let (dx, dy) = (rad.sin(), -rad.cos());
    let (w, h) = (f64::from(area.width()), f64::from(area.height()));
    let half = (w * dx.abs() + h * dy.abs()) / 2.0;
    let (cx, cy) = (
        f64::from(area.left) + w / 2.0,
        f64::from(area.top) + h / 2.0,
    );
    (
        Point::new((cx - dx * half) as f32, (cy - dy * half) as f32),
        Point::new((cx + dx * half) as f32, (cy + dy * half) as f32),
    )
}
