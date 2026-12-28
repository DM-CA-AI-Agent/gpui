//! Drives GPUI from a loop of its own and draws one frame off screen.

#[cfg(all(target_os = "linux", feature = "headless-renderer"))]
fn main() -> anyhow::Result<()> {
    use gpui::{AppContext as _, Context, IntoElement, Render, Window, div, prelude::*, px, rgb};

    struct Label;
    impl Render for Label {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .bg(rgb(0x204060))
                .text_color(rgb(0xffffff))
                .child("Embedded")
        }
    }

    let embedded = gpui_platform_linux::EmbeddedPlatform::new()?;
    let app = gpui::Application::with_platform(embedded.platform()).run_embedded(|_| {});
    let size = gpui::size(px(100.), px(40.));
    let options = || gpui::WindowOptions {
        window_bounds: Some(gpui::WindowBounds::Windowed(gpui::Bounds::new(
            gpui::Point::default(),
            size,
        ))),
        ..Default::default()
    };
    let first = app.open_window(options(), |_, cx| cx.new(|_| Label))?;
    let second = app.open_window(options(), |_, cx| cx.new(|_| Label))?;
    embedded.dispatch_pending()?;

    for (window, scale) in [(first, 1.0), (second, 2.0), (first, 1.5)] {
        let image = app.update(|cx| {
            // Not `WindowHandle::update`, which holds the root view while it draws.
            cx.update_window(window.into(), |_, window, cx| {
                window.set_offscreen_surface(size, scale, cx);
                window.draw(cx).clear(cx);
                window.render_to_image()
            })
        })??;
        let bright = image
            .pixels()
            .iter()
            .filter(|pixel| pixel.iter().take(3).all(|channel| *channel > 200))
            .count();
        println!(
            "{}x{}, {bright} bright pixels",
            image.size().width.0,
            image.size().height.0
        );
    }
    Ok(())
}

#[cfg(not(all(target_os = "linux", feature = "headless-renderer")))]
fn main() {}
