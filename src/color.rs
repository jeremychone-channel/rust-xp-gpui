use gpui::Hsla;
use palette::{FromColor, Hsl, Oklch};

pub fn oklch(l: f32, c: f32, h: f32) -> Hsla {
	oklcha(l, c, h, 1.)
}

pub fn oklcha(l: f32, c: f32, h: f32, a: f32) -> Hsla {
	let hsl: Hsl = Hsl::from_color(Oklch::new(l, c, h));

	Hsla {
		h: hsl.hue.into_positive_degrees() / 360., // palette degrees → GPUI 0..1
		s: hsl.saturation,
		l: hsl.lightness,
		a,
	}

	// NOTE: Could do via Srgb
	// let rgb = Srgb::from_color(Oklch::new(l, c, h));
	// Rgba { r: rgb.red, g: rgb.green, b: rgb.blue, a }.into()
}
