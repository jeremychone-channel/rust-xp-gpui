use gpui::prelude::*;
use gpui::{App, Application, Context, MouseButton, Pixels, Window, WindowBounds, WindowOptions, div, px, rgb, size};
use rust_xp_gpui::win::pos_win;
// use rust_xp_gpui::win::pos_win;

/// (width, height) initial window size
const WIN_DIM: (Pixels, Pixels) = (px(500.), px(500.));

struct Hello;

impl Render for Hello {
	fn render(&mut self, _win: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
		div()
			// -- Layout
			.size_full()
			.flex()
			.justify_center()
			.items_center()
			// -- Style
			.bg(rgb(0x1e1e1e))
			.text_color(rgb(0xffffff))
			.text_xl()
			// -- Content
			.child("Hello, World!")
			// -- Behavior (no id needed for raw mouse events)
			.on_mouse_down(MouseButton::Left, |_evt, _win, _cx| println!("mouse down"))
	}
}

fn main() {
	Application::with_platform(gpui_platform::current_platform(false)).run(|app: &mut App| {
		let bounds = pos_win(app, size(WIN_DIM.0, WIN_DIM.1));

		if let Err(err) = app.open_window(
			WindowOptions {
				window_bounds: Some(WindowBounds::Windowed(bounds)),
				..Default::default()
			},
			|_win, app| app.new(|_| Hello),
		) {
			println!("ERROR \n{err}");
		}

		app.activate(true);
	});
}
