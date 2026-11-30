use gpui::prelude::*;
use gpui::{
	App, Application, BoxShadow, Context, Div, ElementId, Fill, Pixels, SharedString, Stateful, Window, WindowBounds,
	WindowOptions, div, hsla, point, px, rems, size,
};
use rust_xp_gpui::color::oklch;
use rust_xp_gpui::win::pos_win;

/// (width, height) initial window size
const WIN_DIM: (Pixels, Pixels) = (px(500.), px(500.));

#[derive(Debug)]
struct Hello {
	text: SharedString,
	sel_id: Option<ElementId>,
}

/// Constructor
impl Hello {
	fn new(text: impl Into<SharedString>) -> Self {
		Hello {
			text: text.into(),
			sel_id: None,
		}
	}
}

/// Render impl
impl Render for Hello {
	fn render(&mut self, _win: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
		// -- Define text to display
		let text = if let Some(sel_id) = self.sel_id.as_ref() {
			format!("Selected: {sel_id}")
		} else {
			format!("Hello, {}!", self.text)
		};

		// -- Build UI Tree
		div()
			// -- Layout
			.size_full()
			.flex()
			.flex_col()
			.gap_3()
			.justify_center()
			.items_center()
			// -- Style
			.bg(oklch(0.02, 0.0, 0.0))
			.border_1()
			.border_color(oklch(0.22, 0.0, 0.0))
			.text_xl()
			.text_color(oklch(0.92, 0.01, 20.))
			// -- Content
			.child(text)
			.child(
				div()
					// -- Layout
					.flex()
					.gap_4()
					// -- Content
					.child(div().size(rems(16.) / 4.).bg(oklch(0.68, 0.18, 25.))) // red
					.child(div().size_16().bg(oklch(0.70, 0.16, 145.))) // green
					.child(self.new_square(cx, "blue", oklch(0.68, 0.16, 255.)))
					.child(self.new_square(cx, "yellow", oklch(0.66, 0.16, 95.)))
					.child(self.new_square(cx, "black", oklch(0.3, 0.02, 280.))) // dark slate
					.child(self.new_square(cx, "white", oklch(0.7, 0.01, 280.))), // soft white
			)
	}
}

/// Sub Component Factories
impl Hello {
	fn new_square(&self, cx: &mut Context<Self>, id: impl Into<ElementId>, bg: impl Into<Fill>) -> Stateful<Div> {
		let id: ElementId = id.into();
		let selected = self.sel_id.as_ref() == Some(&id); // read state from self

		let shadows = vec![
			// thin rim: crisp edge on black
			BoxShadow {
				color: hsla(0., 0., 1., 0.2),
				offset: point(px(0.), px(0.)),
				blur_radius: px(0.),
				spread_radius: px(1.),
				inset: false,
			},
			// soft glow: wide and faint
			BoxShadow {
				color: hsla(0., 0., 1., 0.33),
				offset: point(px(0.), px(0.)),
				blur_radius: px(12.),
				spread_radius: px(3.),
				inset: false,
			},
		];

		div()
			// -- Identity (must come first: active and on_click need a Stateful<Div>)
			.id(id.clone())
			// -- Layout
			.size_16()
			.flex()
			.items_center()
			.justify_center()
			// -- Style
			.bg(bg)
			.cursor_pointer()
			.shadow(shadows)
			// -- Content
			.when(selected, |d| {
				d.child(
					div()
						// -- Layout
						.size_4()
						// -- Style
						.rounded_full()
						.bg(gpui::white())
						.border_2()
						.border_color(gpui::black()),
				)
			})
			// -- Behavior
			.active(|style| style.shadow(Vec::new())) // pressed style (needs the id)
			//
			// cx.listener gives us `this: &mut HelloWorld` when the click happens
			// (after render, so nothing is leased and updating is safe).
			.on_click(cx.listener(move |this, _evt, _win, cx| {
				// toggle: click the selected square again to deselect
				this.sel_id = if this.sel_id.as_ref() == Some(&id) {
					None
				} else {
					Some(id.clone()) // clone: the handler runs on every click
				};
				cx.notify(); // state changed -> re-render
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
			|_win, app| app.new(|_| Hello::new("San Francisco")),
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
