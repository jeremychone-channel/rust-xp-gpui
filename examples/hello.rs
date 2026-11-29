use gpui::prelude::*;
use gpui::{App, Application, Context, Pixels, Window, WindowBounds, WindowOptions, div, px, rgb, size};
use rust_xp_gpui::win::pos_win;

/// (width, height) initial window size
const WIN_DIM: (Pixels, Pixels) = (px(500.), px(500.));

struct Hello {
	mouse_move_count: u32,
}

impl Hello {
	fn new() -> Hello {
		Hello { mouse_move_count: 0 }
	}
}

impl Render for Hello {
	fn render(&mut self, _win: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
		let text = format!("Hello, World! {}", self.mouse_move_count);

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
			.child(text)
			// -- Behavior (no id needed for raw mouse events)
			.id("hello")
			.on_mouse_move(cx.listener(|this, _evt, _win, cx| {
				this.mouse_move_count += 1;
				cx.notify(); // re-render to show the new count
			}))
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
			|_win, app| app.new(|_| Hello::new()),
		) {
			println!("ERROR \n{err}");
		}

		// bring the window to the front so the first click isn't swallowed
		app.activate(true);

		// -- Quit on close
		app.on_window_closed(|app, _win_id| {
			if app.windows().is_empty() {
				app.quit();
			}
		})
		.detach();
	});
}
