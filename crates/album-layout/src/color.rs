//! Small colour sums on sRGB values 0–1: mixing, and how well one colour reads on another.

pub type Rgb = [f64; 3];

/// `#RRGGBB` as a colour; anything else is black (documents are checked before this).
pub fn rgb(color: &str) -> Rgb {
    let hex = color.strip_prefix('#').unwrap_or("");
    let v = u32::from_str_radix(hex, 16).unwrap_or(0);
    [v >> 16, v >> 8, v].map(|c| f64::from(c & 0xFF) / 255.0)
}

pub fn hex(c: Rgb) -> String {
    let [r, g, b] = c.map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8);
    format!("#{r:02X}{g:02X}{b:02X}")
}

/// `a` moved toward `b` by `t` (0–1).
pub fn mix(a: Rgb, b: Rgb, t: f64) -> Rgb {
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t)
}

/// Relative luminance, as WCAG defines it.
pub fn luminance(c: Rgb) -> f64 {
    let [r, g, b] = c.map(|v| {
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    });
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// WCAG contrast: 1 (the same) to 21 (black on white).
pub fn contrast(a: Rgb, b: Rgb) -> f64 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colours_read_write_and_compare() {
        assert_eq!(hex(rgb("#8A3B12")), "#8A3B12");
        assert_eq!(hex(mix(rgb("#000000"), rgb("#FFFFFF"), 0.5)), "#808080");
        assert!((contrast(rgb("#000000"), rgb("#FFFFFF")) - 21.0).abs() < 1e-9);
        assert!((contrast(rgb("#777777"), rgb("#777777")) - 1.0).abs() < 1e-9);
    }
}
