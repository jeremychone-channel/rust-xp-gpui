//! Window helpers shared across examples.

use gpui::{App, Bounds, Pixels, Point, Size, point, px};

/// Window position, as offsets from the screen's top-right corner:
/// x = distance from the right edge, y = distance from the top
pub const WIN_TOP_RIGHT_POS: Point<Pixels> = point(px(20.), px(400.));

/// Bounds for a window of `win_size`, placed at WIN_TOP_RIGHT_POS
/// from the top-right corner of the primary display.
pub fn pos_win(app: &App, win_size: Size<Pixels>) -> Bounds<Pixels> {
	let Some(display) = app.primary_display() else {
		// no display info: just use the offsets from the top-left
		return Bounds::new(WIN_TOP_RIGHT_POS, win_size);
	};

	let screen = display.bounds();
	let origin = point(
		screen.right() - win_size.width - WIN_TOP_RIGHT_POS.x,
		screen.top() + WIN_TOP_RIGHT_POS.y,
	);

	Bounds::new(origin, win_size)
}
